use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::rc::Rc;

use crate::classify::{bare_pid_form, refuse_unshaped_trace, split_lines};
use crate::errors::BlindgateError;
use crate::model::TraceRead;
use crate::scope::{
    canonical_scoped_based_with_fs, domain_absolute, is_within, normpath, posix_join,
    realpath_with_fs, relative_to, slash_fold, OsFs, TraceFs,
};

const READ_FLAGS: [&str; 2] = ["O_RDONLY", "O_RDWR"];
const NON_CONTENT_FLAGS: [&str; 2] = ["O_PATH", "O_DIRECTORY"];
const UNFINISHED_MARKER: &str = "<unfinished ...>";
const SPLIT_CALLS: [&str; 14] = [
    "chdir",
    "chroot",
    "pivot_root",
    "umount2",
    "fchdir",
    "open",
    "openat",
    "openat2",
    "close",
    "close_range",
    "dup",
    "dup2",
    "dup3",
    "fcntl",
];
const EXEC_CALLS: [&str; 2] = ["execve", "execveat"];

fn is_ws(c: char) -> bool {
    // The whitespace class of the Python patterns counts the
    // file, group, record, and unit separators as whitespace
    // beside the Unicode white space the Rust class already
    // holds, so the matchers read all four as whitespace too.
    c.is_whitespace() || ('\u{001C}'..='\u{001F}').contains(&c)
}

fn skip_ws(line: &str, mut index: usize) -> usize {
    for c in line[index..].chars() {
        if is_ws(c) {
            index += c.len_utf8();
        } else {
            break;
        }
    }
    index
}

fn is_read(flags: &str) -> bool {
    let parts: Vec<&str> = flags.split('|').collect();
    if NON_CONTENT_FLAGS.iter().any(|flag| parts.contains(flag)) {
        return false;
    }
    READ_FLAGS.iter().any(|flag| parts.contains(flag))
}

fn unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// A number read from a trace line, exact at any size.
///
/// The Python reads every number at arbitrary precision, so
/// two numbers past the machine word stay distinct there and
/// must stay distinct here. A number in this reading is only
/// ever held as a key, compared for equality, or compared
/// against zero, and never enters arithmetic, so it is held
/// as its sign and its canonical decimal magnitude, the
/// magnitude spelled with no leading zeros. Equality and
/// order on that holding are exactly the Python integer
/// comparisons, at any size a line can spell.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Num {
    negative: bool,
    digits: String,
}

impl Num {
    /// Read a magnitude spelled in decimal digits.
    ///
    /// Leading zeros fall away and an all zero spelling reads
    /// as zero, and a zero magnitude carries no sign, so a
    /// spelled minus zero reads as the zero the Python reads.
    fn from_decimal(negative: bool, digits: &str) -> Num {
        let magnitude = digits.trim_start_matches('0');
        if magnitude.is_empty() {
            return Num {
                negative: false,
                digits: "0".to_string(),
            };
        }
        Num {
            negative,
            digits: magnitude.to_string(),
        }
    }

    /// Read a magnitude spelled in hex digits.
    ///
    /// The conversion multiplies the standing decimal digits
    /// by sixteen and adds each hex digit in turn, so a hex
    /// spelling of any length reads to its exact decimal
    /// magnitude. The caller passes only hex digits, the run
    /// the token reading measured.
    fn from_hex(negative: bool, hex: &str) -> Num {
        let mut digits: Vec<u8> = vec![0];
        for c in hex.bytes() {
            let add = match c {
                b'0'..=b'9' => u16::from(c - b'0'),
                b'a'..=b'f' => u16::from(c - b'a') + 10,
                b'A'..=b'F' => u16::from(c - b'A') + 10,
                _ => 0,
            };
            let mut carry = add;
            for digit in digits.iter_mut().rev() {
                let value = u16::from(*digit) * 16 + carry;
                *digit = (value % 10) as u8;
                carry = value / 10;
            }
            while carry > 0 {
                digits.insert(0, (carry % 10) as u8);
                carry /= 10;
            }
        }
        let spelled: String = digits.iter().map(|digit| (b'0' + digit) as char).collect();
        Num::from_decimal(negative, &spelled)
    }

    fn is_zero(&self) -> bool {
        self.digits == "0"
    }

    fn is_negative(&self) -> bool {
        self.negative
    }
}

/// Order two canonical decimal magnitudes.
///
/// A longer magnitude is the larger number, and two of the
/// same length order as their spellings order.
fn magnitude_order(first: &str, second: &str) -> Ordering {
    first
        .len()
        .cmp(&second.len())
        .then_with(|| first.cmp(second))
}

impl Ord for Num {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => magnitude_order(&self.digits, &other.digits),
            (true, true) => magnitude_order(&other.digits, &self.digits),
        }
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<i64> for Num {
    fn from(value: i64) -> Self {
        let text = value.to_string();
        match text.strip_prefix('-') {
            Some(digits) => Num::from_decimal(true, digits),
            None => Num::from_decimal(false, &text),
        }
    }
}

/// Read one recorded return token, in decimal or in hex.
///
/// The token may carry a minus sign on either form, the reading
/// the recorded return rule states. The reading is exact at any
/// size, because the Python keeps two numbers past the machine
/// word distinct, and a return held as a descriptor number must
/// stay the number its line spelled. A decimal token spelled
/// with a leading zero reads as the decimal it spells, the
/// stated limit the contract names,
/// because the Python conversion at base zero refuses the
/// spelling and crashes, and a crash is not a reading.
fn return_token(text: &str) -> Option<Num> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let (negative, digits) = if bytes[0] == b'-' {
        (true, &text[1..])
    } else {
        (false, text)
    };
    if let Some(hex) = digits.strip_prefix("0x") {
        let count = hex.len()
            - hex
                .trim_start_matches(|c: char| c.is_ascii_hexdigit())
                .len();
        if count > 0 {
            return Some(Num::from_hex(negative, &hex[..count]));
        }
    }
    let digits_bytes = digits.as_bytes();
    let mut count = 0;
    while count < digits_bytes.len() && digits_bytes[count].is_ascii_digit() {
        count += 1;
    }
    if count == 0 {
        return None;
    }
    Some(Num::from_decimal(negative, &digits[..count]))
}

/// Find the first recorded return a line carries after a point.
///
/// An equals sign that no return token follows is passed over,
/// and the search settles on the first equals sign a whole
/// number token does follow, the reading the Python return
/// pattern gives the tail of a call line.
fn find_return(rest: &str) -> Option<Num> {
    let bytes = rest.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'=' {
            let at = skip_ws(rest, index + 1);
            if let Some(value) = return_token(&rest[at..]) {
                return Some(value);
            }
        }
        index += 1;
    }
    None
}

/// Read a run of decimal digits as a number, exactly.
///
/// The Python reads such a run at arbitrary precision, so the
/// same digits read to the same number wherever a line spells
/// them, and two different numbers past the machine word stay
/// two numbers here as they do there.
fn parse_number(digits: &str) -> Num {
    Num::from_decimal(false, digits)
}

/// The process key of a trace line, its number or the shared one.
///
/// Lines with no process id prefix share one bucket of their
/// own, keyed by the empty key, exactly as one unnumbered
/// stream was treated by the earlier slices. Digits read in
/// ASCII only, the limit the Round 15 review fixes state.
type PidKey = Option<Num>;

fn pid_key(line: &str) -> PidKey {
    let s = line.trim_start_matches(is_ws);
    let digits = s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 {
        return None;
    }
    let rest = &s[digits..];
    if rest.chars().next().is_some_and(is_ws) {
        Some(parse_number(&s[..digits]))
    } else {
        None
    }
}

/// Match the prefix every call pattern opens with.
///
/// Leading whitespace and an optional process number and its
/// whitespace, and the return is the index the call name
/// starts at.
fn prefix_end(line: &str) -> usize {
    let mut index = skip_ws(line, 0);
    let digits = line[index..].len()
        - line[index..]
            .trim_start_matches(|c: char| c.is_ascii_digit())
            .len();
    if digits > 0 {
        let after = skip_ws(line, index + digits);
        if after > index + digits {
            index = after;
        }
    }
    index
}

/// Read an identifier at a position, with no shape after it.
fn name_at(line: &str, index: usize) -> Option<(&str, usize)> {
    let bytes = line.as_bytes();
    let first = *bytes.get(index)?;
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return None;
    }
    let mut end = index + 1;
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    Some((&line[index..end], end))
}

/// Read a call name hard against its opening parenthesis.
///
/// Returns the name and the index just after the parenthesis.
fn call_at(line: &str, index: usize) -> Option<(&str, usize)> {
    let (name, end) = name_at(line, index)?;
    if line.as_bytes().get(end) != Some(&b'(') {
        return None;
    }
    Some((name, end + 1))
}

/// Read the call a line names at its call position, if it names one.
fn call_name_of(line: &str) -> Option<(&str, usize)> {
    call_at(line, prefix_end(line))
}

/// Match the call a whole line pattern names, returning the
/// index just after its opening parenthesis.
fn named_call(line: &str, wanted: &str) -> Option<usize> {
    let (name, after) = call_name_of(line)?;
    if name == wanted {
        Some(after)
    } else {
        None
    }
}

/// Read a run of decimal digits at a position.
fn digits_at(line: &str, index: usize) -> Option<(&str, usize)> {
    let bytes = line.as_bytes();
    let mut end = index;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end == index {
        None
    } else {
        Some((&line[index..end], end))
    }
}

/// Read a run of flag characters at a position, its end index.
fn flag_run_end(line: &str, index: usize) -> usize {
    let bytes = line.as_bytes();
    let mut end = index;
    while end < bytes.len()
        && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_' || bytes[end] == b'|')
    {
        end += 1;
    }
    end
}

/// Read a flag list at a position, its end index.
///
/// The list is a run of flag characters extended by bars
/// with whitespace standing around them, so the spaced form
/// of a list reads whole beside the unspaced form (S43-6).
/// A list standing in neither form ends where the run
/// reading ends.
fn flag_list_end(line: &str, index: usize) -> usize {
    let bytes = line.as_bytes();
    let mut end = flag_run_end(line, index);
    if end > index && bytes[end - 1] == b'|' {
        return end;
    }
    loop {
        let mut at = end;
        while at < bytes.len() && is_ws(bytes[at] as char) {
            at += 1;
        }
        if bytes.get(at) != Some(&b'|') {
            return end;
        }
        let mut next = at + 1;
        while next < bytes.len() && is_ws(bytes[next] as char) {
            next += 1;
        }
        match bytes.get(next) {
            Some(byte) if byte.is_ascii_alphanumeric() || *byte == b'_' => {
                end = flag_run_end(line, next);
                if bytes[end - 1] == b'|' {
                    return end;
                }
            }
            _ => return end,
        }
    }
}

/// Read a quoted string at a position.
///
/// Returns the raw inner text with its escapes still spelled
/// as strace spelled them and the index just after the closing
/// quote, the shape the path patterns of the calls all carry.
fn quoted_at(line: &str, index: usize) -> Option<(&str, usize)> {
    let bytes = line.as_bytes();
    if bytes.get(index) != Some(&b'"') {
        return None;
    }
    let mut cursor = index + 1;
    loop {
        match bytes.get(cursor) {
            None => return None,
            Some(b'\\') => cursor += 2,
            Some(b'"') => return Some((&line[index + 1..cursor], cursor + 1)),
            Some(_) => cursor += 1,
        }
    }
}

/// Match the closing parenthesis a whole line pattern's tail
/// carries, returning the index just after it.
fn close_paren(line: &str, index: usize) -> Option<usize> {
    let at = skip_ws(line, index);
    if line.as_bytes().get(at) == Some(&b')') {
        Some(at + 1)
    } else {
        None
    }
}

/// Read the argument pattern the quoted path calls carry.
///
/// One argument pattern per call, held once, serves the whole
/// line reading and the keep reading alike, so the two
/// readings of a call shape cannot drift apart.
fn args_quoted_path(line: &str, index: usize) -> Option<(&str, usize)> {
    quoted_at(line, skip_ws(line, index))
}

/// Read the argument pattern the one number calls carry.
fn args_one_number(line: &str, index: usize) -> Option<(&str, usize)> {
    digits_at(line, skip_ws(line, index))
}

/// Read the argument pattern the dup pair calls carry.
fn args_pair(line: &str, index: usize) -> Option<(Num, Num, usize)> {
    let (first, end) = digits_at(line, skip_ws(line, index))?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let (second, end) = digits_at(line, skip_ws(line, at + 1))?;
    Some((parse_number(first), parse_number(second), end))
}

/// Read the dup3 argument pattern, with its optional flags.
fn args_dup3(line: &str, index: usize) -> Option<(Num, Num, usize)> {
    let (first, second, end) = args_pair(line, index)?;
    let probe = skip_ws(line, end);
    if line.as_bytes().get(probe) == Some(&b',') {
        let flags_start = skip_ws(line, probe + 1);
        let flags_end = flag_run_end(line, flags_start);
        if flags_end > flags_start {
            return Some((first, second, flags_end));
        }
    }
    Some((first, second, end))
}

/// The fcntl readings, by the command the line carries.
///
/// The argument pattern states its third argument by command,
/// a descriptor flags value for the set flags shape and a
/// decimal requested floor for the two duplicating shapes, so
/// a line of any other command or a duplicating command
/// carrying the wrong argument kind fails the reading by shape.
enum FcntlArgs {
    SetFd(String),
    DupFd { cloexec: bool },
}

fn args_fcntl(line: &str, index: usize) -> Option<(Num, FcntlArgs, usize)> {
    let (digits, end) = digits_at(line, skip_ws(line, index))?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let at = skip_ws(line, at + 1);
    let fd = parse_number(digits);
    if let Some(after) = literal_at(line, at, "F_SETFD") {
        let comma = skip_ws(line, after);
        if line.as_bytes().get(comma) == Some(&b',') {
            let start = skip_ws(line, comma + 1);
            let flags_end = flag_run_end(line, start);
            if flags_end > start {
                return Some((
                    fd,
                    FcntlArgs::SetFd(line[start..flags_end].to_string()),
                    flags_end,
                ));
            }
        }
    }
    for (literal, cloexec) in [("F_DUPFD_CLOEXEC", true), ("F_DUPFD", false)] {
        if let Some(after) = literal_at(line, at, literal) {
            let comma = skip_ws(line, after);
            if line.as_bytes().get(comma) == Some(&b',') {
                if let Some((_, floor_end)) = digits_at(line, skip_ws(line, comma + 1)) {
                    return Some((fd, FcntlArgs::DupFd { cloexec }, floor_end));
                }
            }
        }
    }
    None
}

fn literal_at(line: &str, index: usize, literal: &str) -> Option<usize> {
    if line[index..].starts_with(literal) {
        Some(index + literal.len())
    } else {
        None
    }
}

/// The whole line reading of a chdir line.
fn match_chdir(line: &str) -> Option<(&str, usize)> {
    let (raw, end) = args_quoted_path(line, named_call(line, "chdir")?)?;
    Some((raw, close_paren(line, end)?))
}

/// The whole line reading of a chroot line.
fn match_chroot(line: &str) -> Option<(&str, usize)> {
    let (raw, end) = args_quoted_path(line, named_call(line, "chroot")?)?;
    Some((raw, close_paren(line, end)?))
}

/// The whole line reading of a pivot_root line.
///
/// The second argument is read with the first, the root
/// state set from the first alone under S43-2 and the
/// graft standing set from the second under S44-2, so
/// the reading hands both arguments back.
fn match_pivot_root(line: &str) -> Option<(&str, &str, usize)> {
    let (raw, end) = args_quoted_path(line, named_call(line, "pivot_root")?)?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let (second, end) = args_quoted_path(line, at + 1)?;
    Some((raw, second, close_paren(line, end)?))
}

/// The whole line reading of an umount2 line.
///
/// The target is the quoted path the call carries and
/// the flags stand after it as the run of flag
/// characters the dup3 reading already measures, a zero
/// standing as that run of one digit. The flags value
/// itself is never judged, the drop of S44-6 standing
/// under either flag form, so the reading hands back
/// the target and the end alone.
fn match_umount2(line: &str) -> Option<(&str, usize)> {
    let (raw, end) = args_quoted_path(line, named_call(line, "umount2")?)?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let flags_start = skip_ws(line, at + 1);
    let flags_end = flag_run_end(line, flags_start);
    if flags_end == flags_start {
        return None;
    }
    Some((raw, close_paren(line, flags_end)?))
}

/// The filesystem type a mount line carries, in the
/// shapes the printer prints it.
///
/// A name stands as a quoted string, the null spelling
/// stands for no name, and a bare address stands where
/// the caller passed an empty string, the shape the
/// raw captures on this machine carry.
enum MountType {
    Name,
    Null,
    Bare,
}

/// Read the null spelling at a position, its end index.
///
/// The spelling is the word NULL standing as its own
/// token, a longer word opening with it reading as
/// something else entirely.
fn null_at(line: &str, index: usize) -> Option<usize> {
    let end = literal_at(line, index, "NULL")?;
    match line.as_bytes().get(end) {
        None => Some(end),
        Some(byte) if !(byte.is_ascii_alphanumeric() || *byte == b'_') => Some(end),
        _ => None,
    }
}

/// Read one mount argument standing as a spelling or
/// as the null spelling.
///
/// Returns the spelling where one stands and nothing
/// for the argument where the null spelling stands,
/// and fails the shape where neither stands.
fn mount_spelling_at(line: &str, index: usize) -> Option<(Option<String>, usize)> {
    let at = skip_ws(line, index);
    if let Some(end) = null_at(line, at) {
        return Some((None, end));
    }
    let (raw, end) = quoted_at(line, at)?;
    Some((Some(unescape(raw)), end))
}

/// Read the filesystem type argument of a mount line.
///
/// The type stands as a quoted name or as the null
/// spelling or as a bare address, a run the printer
/// spells for an empty string, and every shape is
/// read past under S45-2, the name alone carrying a
/// judgement of the slice.
fn mount_type_at(line: &str, index: usize) -> Option<(MountType, usize)> {
    let at = skip_ws(line, index);
    if let Some(end) = null_at(line, at) {
        return Some((MountType::Null, end));
    }
    if let Some((_, end)) = quoted_at(line, at) {
        return Some((MountType::Name, end));
    }
    let bytes = line.as_bytes();
    if bytes.get(at) == Some(&b'0') {
        let mut end = at;
        while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
            end += 1;
        }
        if end > at {
            return Some((MountType::Bare, end));
        }
    }
    None
}

/// Read the data argument of a mount line, read past
/// in every shape it stands in under S45-2.
///
/// The data stands as the null spelling or as a bare
/// address or as a quoted string, and a quoted string
/// the printer cut short carries its three dots after
/// the closing quote in the printed line.
fn mount_data_at(line: &str, index: usize) -> Option<usize> {
    let at = skip_ws(line, index);
    if let Some(end) = null_at(line, at) {
        return Some(end);
    }
    if let Some((_, end)) = quoted_at(line, at) {
        if line[end..].starts_with("...") {
            return Some(end + 3);
        }
        return Some(end);
    }
    let bytes = line.as_bytes();
    let mut end = at;
    while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
        end += 1;
    }
    if end > at && bytes[at].is_ascii_digit() {
        return Some(end);
    }
    None
}

/// The parts of a mount line the whole line reading
/// hands back, the source and target spellings as they
/// stand, the filesystem type, the flag tokens, and
/// the end of the reading in the line.
type MountLine = (
    Option<String>,
    Option<String>,
    MountType,
    Vec<String>,
    usize,
);

/// The whole line reading of a mount line.
///
/// The five arguments stand in the shapes S45-2
/// states, the source and the target as spellings or
/// as the null spelling, the filesystem type in its
/// three shapes, the flags as a list of names or as
/// zero with any bare numeric remainder in the list
/// read past by the flag list reading, and the data
/// read past in every shape it stands in. The reading
/// hands back the source and target spellings as they
/// stand, the type, and the flag tokens the line
/// carries. The call stands outside the reassembly
/// family, so no keep reading stands beside this one.
fn match_mount(line: &str) -> Option<MountLine> {
    let (source, end) = mount_spelling_at(line, named_call(line, "mount")?)?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let (target, end) = mount_spelling_at(line, at + 1)?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let (fstype, end) = mount_type_at(line, at + 1)?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let flags_start = skip_ws(line, at + 1);
    let flags_end = flag_list_end(line, flags_start);
    if flags_end == flags_start {
        return None;
    }
    let flags: Vec<String> = line[flags_start..flags_end]
        .split('|')
        .map(|token| token.trim_matches(is_ws).to_string())
        .collect();
    let at = skip_ws(line, flags_end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let end = mount_data_at(line, at + 1)?;
    Some((source, target, fstype, flags, close_paren(line, end)?))
}

/// The whole line reading of a one number call, by its name.
fn match_number_call(line: &str, name: &str) -> Option<(Num, usize)> {
    let (digits, end) = args_one_number(line, named_call(line, name)?)?;
    Some((parse_number(digits), close_paren(line, end)?))
}

/// The whole line reading of a dup2 line.
fn match_dup2(line: &str) -> Option<(Num, Num, usize)> {
    args_pair(line, named_call(line, "dup2")?)
}

/// The whole line reading of a dup3 line.
fn match_dup3(line: &str) -> Option<(Num, Num, usize)> {
    args_dup3(line, named_call(line, "dup3")?)
}

/// Read the argument pattern the close_range call carries.
///
/// Two descriptor numbers and the flags text that follows
/// them, the flags read as the run of flag characters the
/// dup3 reading already measures, a zero standing as that
/// run of one digit. One argument pattern serves the whole
/// line reading and the keep reading alike.
fn args_close_range(line: &str, index: usize) -> Option<(Num, Num, String, usize)> {
    let (first, last, end) = args_pair(line, index)?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let flags_start = skip_ws(line, at + 1);
    let flags_end = flag_run_end(line, flags_start);
    if flags_end == flags_start {
        return None;
    }
    Some((
        first,
        last,
        line[flags_start..flags_end].to_string(),
        flags_end,
    ))
}

/// The whole line reading of a close_range line.
fn match_close_range(line: &str) -> Option<(Num, Num, String, usize)> {
    let (first, last, flags, end) = args_close_range(line, named_call(line, "close_range")?)?;
    Some((first, last, flags, close_paren(line, end)?))
}

/// The whole line reading of an fcntl line.
fn match_fcntl(line: &str) -> Option<(Num, FcntlArgs, usize)> {
    let (fd, args, end) = args_fcntl(line, named_call(line, "fcntl")?)?;
    Some((fd, args, close_paren(line, end)?))
}

/// The whole line reading of an open line.
///
/// The pattern ends where its flags argument ends without
/// capturing it, and the flags text is read back from the
/// matched region by the flags tail reading.
fn match_open(line: &str) -> Option<(&str, usize)> {
    let (raw, end) = args_quoted_path(line, named_call(line, "open")?)?;
    let at = skip_ws(line, end);
    if line.as_bytes().get(at) != Some(&b',') {
        return None;
    }
    let flags_start = skip_ws(line, at + 1);
    let flags_end = flag_run_end(line, flags_start);
    if flags_end == flags_start {
        return None;
    }
    Some((raw, flags_end))
}

/// The keep reading of a chroot half.
fn keep_chroot(prefix: &str) -> bool {
    let Some(after) = named_call(prefix, "chroot") else {
        return false;
    };
    match args_quoted_path(prefix, after) {
        Some((_, end)) => skip_ws(prefix, end) == prefix.len(),
        None => false,
    }
}

/// The keep reading of a pivot_root half.
///
/// The judgement needs the first argument alone, S43-2
/// setting the state from it and reading the second past,
/// so a split standing after the first argument is kept on
/// the footing chdir stands on, with the comma standing or
/// not, and a split standing after both arguments is kept
/// as it always was. A split inside the second argument's
/// own string keeps nothing, the truncated line class of
/// S6-5, the second argument standing incomplete in the
/// half that is present.
fn keep_pivot_root(prefix: &str) -> bool {
    let Some(after) = named_call(prefix, "pivot_root") else {
        return false;
    };
    let Some((_, end)) = args_quoted_path(prefix, after) else {
        return false;
    };
    let at = skip_ws(prefix, end);
    if at == prefix.len() {
        return true;
    }
    if prefix.as_bytes().get(at) != Some(&b',') {
        return false;
    }
    let at = skip_ws(prefix, at + 1);
    if at == prefix.len() {
        return true;
    }
    match args_quoted_path(prefix, at) {
        Some((_, end)) => skip_ws(prefix, end) == prefix.len(),
        None => false,
    }
}

/// The keep reading of an umount2 half.
///
/// The footing is the one pivot_root stands on under
/// S44-6. The judgement needs the target alone, so a
/// split standing after the target is kept, with the
/// comma standing or not, and a split standing after
/// both arguments is kept as it always was, the flags
/// standing as the run of flag characters the whole
/// line reading measures and carrying no judgement of
/// their own. A split inside the target's own string
/// keeps nothing, the truncated line class of S6-5.
fn keep_umount2(prefix: &str) -> bool {
    let Some(after) = named_call(prefix, "umount2") else {
        return false;
    };
    let Some((_, end)) = args_quoted_path(prefix, after) else {
        return false;
    };
    let at = skip_ws(prefix, end);
    if at == prefix.len() {
        return true;
    }
    if prefix.as_bytes().get(at) != Some(&b',') {
        return false;
    }
    let at = skip_ws(prefix, at + 1);
    if at == prefix.len() {
        return true;
    }
    flag_run_end(prefix, at) == prefix.len() && flag_run_end(prefix, at) > at
}

/// The keep reading of a chdir half.
fn keep_chdir(prefix: &str) -> bool {
    let Some(after) = named_call(prefix, "chdir") else {
        return false;
    };
    match args_quoted_path(prefix, after) {
        Some((_, end)) => skip_ws(prefix, end) == prefix.len(),
        None => false,
    }
}

/// The keep reading of a one number call half, by its name.
fn keep_number_call(prefix: &str, name: &str) -> bool {
    let Some(after) = named_call(prefix, name) else {
        return false;
    };
    match args_one_number(prefix, after) {
        Some((_, end)) => skip_ws(prefix, end) == prefix.len(),
        None => false,
    }
}

/// The keep reading of a dup2 half.
fn keep_dup2(prefix: &str) -> bool {
    let Some(after) = named_call(prefix, "dup2") else {
        return false;
    };
    match args_pair(prefix, after) {
        Some((_, _, end)) => skip_ws(prefix, end) == prefix.len(),
        None => false,
    }
}

/// The keep reading of a close_range half.
fn keep_close_range(prefix: &str) -> bool {
    let Some(after) = named_call(prefix, "close_range") else {
        return false;
    };
    match args_close_range(prefix, after) {
        Some((_, _, _, end)) => skip_ws(prefix, end) == prefix.len(),
        None => false,
    }
}

/// The keep reading of a dup3 half.
fn keep_dup3(prefix: &str) -> bool {
    let Some(after) = named_call(prefix, "dup3") else {
        return false;
    };
    match args_dup3(prefix, after) {
        Some((_, _, end)) => skip_ws(prefix, end) == prefix.len(),
        None => false,
    }
}

/// The keep reading of an fcntl half.
fn keep_fcntl(prefix: &str) -> bool {
    let Some(after) = named_call(prefix, "fcntl") else {
        return false;
    };
    match args_fcntl(prefix, after) {
        Some((_, _, end)) => skip_ws(prefix, end) == prefix.len(),
        None => false,
    }
}

struct OpenatMatch<'a> {
    dirfd: &'a str,
    raw_path: &'a str,
    flags: &'a str,
    resolve: Option<&'a str>,
    end: usize,
}

/// Read one openat call shape starting just after its name.
///
/// The reading mirrors the Python pattern piece by piece. The
/// descriptor token runs to the first comma, the path is the
/// quoted string the call carries with its escapes still spelled
/// as strace spelled them, and the flags are the run of flag
/// characters that follows. Anything else fails the shape at
/// this position, and the search then tries a later position.
fn try_openat_at(line: &str, start: usize) -> Option<OpenatMatch<'_>> {
    let bytes = line.as_bytes();
    // The descriptor segment runs to the first comma, and any
    // segment of at least one character holds the shape, the
    // reading the Python pattern gives its lazy descriptor
    // group, so a segment of one blank stands as the token.
    let comma = line[start..].find(',').map(|at| start + at)?;
    if comma == start {
        return None;
    }
    let mut index = skip_ws(line, comma + 1);
    if bytes.get(index) != Some(&b'"') {
        return None;
    }
    let path_start = index + 1;
    let mut cursor = path_start;
    let path_end = loop {
        match bytes.get(cursor) {
            None => return None,
            Some(b'\\') => cursor += 2,
            Some(b'"') => break cursor,
            Some(_) => cursor += 1,
        }
    };
    index = skip_ws(line, path_end + 1);
    if bytes.get(index) != Some(&b',') {
        return None;
    }
    index = skip_ws(line, index + 1);
    let flags_start = index;
    while index < bytes.len()
        && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_' || bytes[index] == b'|')
    {
        index += 1;
    }
    if index == flags_start {
        return None;
    }
    Some(OpenatMatch {
        dirfd: &line[start..comma],
        raw_path: &line[path_start..path_end],
        flags: &line[flags_start..index],
        resolve: None,
        end: index,
    })
}

fn find_openat(line: &str) -> Option<OpenatMatch<'_>> {
    let mut start = 0;
    while let Some(found) = line[start..].find("openat(") {
        let at = start + found;
        if let Some(matched) = try_openat_at(line, at + "openat(".len()) {
            return Some(matched);
        }
        start = at + 1;
    }
    None
}

/// Read one openat2 call shape starting just after its name.
///
/// The reading stands beside the openat reading and produces
/// the same match. The descriptor segment and the quoted path
/// read exactly as openat's do. The open_how struct then stands
/// in braces, and its flags field is read by name where the
/// captures print it, first in the struct, its value running
/// as the same run of flag characters openat carries. The
/// mode field is read past to the closing brace and never
/// judged, the judgement having no use for it, and the resolve
/// field is read by name where it stands in the struct under
/// S32-2, its value running as the same run of flag characters
/// the flags value runs as. A struct carrying no resolve field
/// reads under a resolve of zero, and a resolve field standing
/// with no readable value fails the shape on the footing
/// S17-2 states for an unreadable flags field. The size
/// argument after the struct is read past with nothing asked
/// of its value. A struct with no readable flags field fails
/// the shape, under S17-2.
fn try_openat2_at(line: &str, start: usize) -> Option<OpenatMatch<'_>> {
    let bytes = line.as_bytes();
    let comma = line[start..].find(',').map(|at| start + at)?;
    if comma == start {
        return None;
    }
    let mut index = skip_ws(line, comma + 1);
    if bytes.get(index) != Some(&b'"') {
        return None;
    }
    let path_start = index + 1;
    let mut cursor = path_start;
    let path_end = loop {
        match bytes.get(cursor) {
            None => return None,
            Some(b'\\') => cursor += 2,
            Some(b'"') => break cursor,
            Some(_) => cursor += 1,
        }
    };
    index = skip_ws(line, path_end + 1);
    if bytes.get(index) != Some(&b',') {
        return None;
    }
    index = skip_ws(line, index + 1);
    if bytes.get(index) != Some(&b'{') {
        return None;
    }
    index = skip_ws(line, index + 1);
    if !line[index..].starts_with("flags=") {
        return None;
    }
    index += "flags=".len();
    let flags_start = index;
    while index < bytes.len()
        && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_' || bytes[index] == b'|')
    {
        index += 1;
    }
    if index == flags_start {
        return None;
    }
    let flags_end = index;
    let close = line[index..].find('}').map(|at| index + at)?;
    let mut resolve = None;
    for field in line[flags_end..close].split(',') {
        let field = field.trim_matches(is_ws);
        let Some(value) = field.strip_prefix("resolve=") else {
            continue;
        };
        let value_end = value
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '|'))
            .unwrap_or(value.len());
        if value_end == 0 {
            return None;
        }
        resolve = Some(&value[..value_end]);
    }
    index = skip_ws(line, close + 1);
    if bytes.get(index) != Some(&b',') {
        return None;
    }
    index = skip_ws(line, index + 1);
    let size_start = index;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    if index == size_start {
        return None;
    }
    Some(OpenatMatch {
        dirfd: &line[start..comma],
        raw_path: &line[path_start..path_end],
        flags: &line[flags_start..flags_end],
        resolve,
        end: index,
    })
}

fn find_openat2(line: &str) -> Option<OpenatMatch<'_>> {
    let mut start = 0;
    while let Some(found) = line[start..].find("openat2(") {
        let at = start + found;
        if let Some(matched) = try_openat2_at(line, at + "openat2(".len()) {
            return Some(matched);
        }
        start = at + 1;
    }
    None
}

/// The resolve rules a slice 32 reading governs, read from
/// one openat2 resolve value under S32-2.
///
/// The value names its rules joined by the bar, or stands as
/// a number carrying the same rules in its bits. A name the
/// reading does not govern is read past and spends nothing,
/// the filesystem bound of RESOLVE_NO_XDEV and the magic
/// link bound of RESOLVE_NO_MAGICLINKS among them, under
/// the stated limit S32-7 records.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ResolveRules {
    beneath: bool,
    in_root: bool,
    no_symlinks: bool,
}

impl ResolveRules {
    fn governs(self) -> bool {
        self.beneath || self.in_root || self.no_symlinks
    }
}

/// The rules a standing root state judges an absolute
/// spelling under (S43-3). The root directory the state
/// names stands as the root of the settlement, exactly as
/// RESOLVE_IN_ROOT stands its base as root, so the one
/// modelled reading serves both.
const ROOT_RULES: ResolveRules = ResolveRules {
    beneath: false,
    in_root: true,
    no_symlinks: false,
};

fn resolve_rules(text: Option<&str>) -> ResolveRules {
    let mut rules = ResolveRules {
        beneath: false,
        in_root: false,
        no_symlinks: false,
    };
    let Some(text) = text else {
        return rules;
    };
    for token in text.split('|') {
        let token = token.trim_matches(is_ws);
        match token {
            "RESOLVE_BENEATH" => rules.beneath = true,
            "RESOLVE_IN_ROOT" => rules.in_root = true,
            "RESOLVE_NO_SYMLINKS" => rules.no_symlinks = true,
            _ => {
                if let Some(bits) = parse_resolve_number(token) {
                    rules.beneath = rules.beneath || bits & 0x08 != 0;
                    rules.in_root = rules.in_root || bits & 0x10 != 0;
                    rules.no_symlinks = rules.no_symlinks || bits & 0x04 != 0;
                }
            }
        }
    }
    rules
}

/// Read a resolve token standing as a number, decimal or
/// hex, the forms a value the captures do not name could
/// stand in. Anything else reads as no number.
fn parse_resolve_number(token: &str) -> Option<u64> {
    if token.is_empty() {
        return None;
    }
    if let Some(hex) = token.strip_prefix("0x") {
        return u64::from_str_radix(hex, 16).ok();
    }
    if token.bytes().all(|byte| byte.is_ascii_digit()) {
        return token.parse().ok();
    }
    None
}

/// Settle a path spelling against a base directory with the
/// base standing as the floor of the settlement.
///
/// The dot segments settle as the lexical settlement settles
/// them, except that a parent step that would rise above the
/// base settles as standing at the base, under the clamp of
/// S32-3 and the root standing of S32-4. The spelling comes
/// back absolute, standing at or beneath the base.
fn settle_clamped(base: &str, raw: &str) -> String {
    let mut stack: Vec<&str> = Vec::new();
    for part in raw.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            part => stack.push(part),
        }
    }
    if stack.is_empty() {
        return base.to_string();
    }
    posix_join(base, &stack.join("/"))
}

/// Settle a relative spelling lexically from a base
/// directory, with a floor standing beneath the base.
///
/// The dot segments settle from the base's own components,
/// a parent step that would rise above the floor settling
/// as standing at the floor, under the clamp a standing
/// root states in S43-3. The spelling comes back absolute,
/// standing at or beneath the base and never above the
/// floor.
fn settle_clamped_from(base: &str, floor: &str, raw: &str) -> String {
    let mut stack: Vec<&str> = Vec::new();
    let under = if floor == "/" {
        base.trim_start_matches('/')
    } else if base == floor {
        ""
    } else {
        base.strip_prefix(&format!("{floor}/")).unwrap_or("")
    };
    for part in under.split('/') {
        if !part.is_empty() {
            stack.push(part);
        }
    }
    for part in raw.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            part => stack.push(part),
        }
    }
    if stack.is_empty() {
        return floor.to_string();
    }
    posix_join(floor, &stack.join("/"))
}

/// Settle a relative spelling against a base directory
/// standing under a standing root, the root standing as
/// the floor of the settlement.
///
/// The lexical settlement settles the spelling's dot
/// segments from the base with the root as its floor, and
/// the landing resolves by the bounded walk under the
/// same standing, a parent step settling as standing at
/// the root and a symlink the walk meets settling under
/// the root, the standing S43-3 states for spellings read
/// under a root. Returns the settled spelling and the
/// landing it resolves to.
fn settle_relative_under_root(
    base: &str,
    standing_root: &str,
    raw: &str,
    fs: &dyn TraceFs,
    walk: &Walk,
) -> (String, String) {
    let spelled = settle_clamped_from(base, standing_root, raw);
    let mut seen = HashMap::new();
    let mut ctx = standing_root.to_string();
    let mut via = None;
    let (walked, _) = join_beneath(
        standing_root,
        base,
        raw,
        &mut seen,
        fs,
        walk,
        &mut ctx,
        &mut via,
    );
    (spelled, normpath(&walked))
}

/// Scope a relative spelling settled under a standing
/// root to the gate root.
///
/// The pair stands as the standing scoping's pair stands
/// on the clamped settlement. The first item is the
/// landing relative to the gate root when the landing
/// stands inside it, and the second is the landing itself
/// when the settled spelling stands inside the gate root
/// or hangs from a parent the bounded walk resolves inside
/// it while the landing stands outside it. A landing on
/// the gate root itself or on the base itself names no
/// file and lands in neither item.
fn clamped_scoped(
    raw: &str,
    base: &str,
    standing_root: &str,
    root: &str,
    fs: &dyn TraceFs,
    walk: &Walk,
) -> (Option<String>, Option<String>) {
    let (spelled, resolved) = settle_relative_under_root(base, standing_root, raw, fs, walk);
    if resolved == root {
        return (None, None);
    }
    if resolved == realpath_with_fs(base, fs) {
        return (None, None);
    }
    if let Some(relative) = relative_to(&resolved, root) {
        return (Some(relative), None);
    }
    let parent = parent_spelling(&spelled);
    let parent_resolved = realpath_beneath(&parent, standing_root, fs, walk);
    if is_within(&spelled, root) || is_within(&parent_resolved, root) {
        return (None, Some(resolved));
    }
    (None, None)
}

/// The parent of a settled absolute spelling, lexically.
///
/// The spelling is already settled, so its parent is the
/// text before its last separator, or the root where no
/// parent stands above it.
fn parent_spelling(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/".to_string();
    }
    match trimmed.rfind('/') {
        Some(0) | None => "/".to_string(),
        Some(index) => trimmed[..index].to_string(),
    }
}

/// Resolve a settled spelling the way the bounded walk
/// resolves it, the base standing as the root of the walk.
///
/// The walk settles one component at a time against the
/// filesystem, the way the standing realpath walk settles
/// them, with the base standing where that walk's root
/// stands. A component that is a symlink is followed by
/// resolving its target under the same standing, an absolute
/// target restarting the walk at the base and a parent step
/// settling as standing at the base, so the walk never
/// leaves the base's tree. A link met again while its own
/// resolution is still open is a loop, and there the walk
/// rests the way the standing walk rests, returning the link
/// as it was spelled with the rest of the path joined
/// unchanged behind it.
fn realpath_beneath(spelled: &str, base: &str, fs: &dyn TraceFs, walk: &Walk) -> String {
    realpath_beneath_full(spelled, base, fs, walk).0
}

/// Resolve a settled spelling by the bounded walk,
/// standing in the walk's end state beside the landing.
///
/// The full form of the bounded resolution, handing
/// back the context and the world the walk stands in
/// at its end beside the landing it resolves to, the
/// standings a settlement at the landing arise under.
fn realpath_beneath_full(
    spelled: &str,
    base: &str,
    fs: &dyn TraceFs,
    walk: &Walk,
) -> (String, String, Option<u64>) {
    let boundary = normpath(base);
    let tail = if boundary == "/" {
        spelled.trim_start_matches('/')
    } else if spelled == boundary {
        ""
    } else {
        match spelled.strip_prefix(&format!("{boundary}/")) {
            Some(tail) => tail,
            None => return (realpath_with_fs(spelled, fs), boundary, None),
        }
    };
    let mut seen: HashMap<String, Option<String>> = HashMap::new();
    let mut ctx = boundary.clone();
    let mut via = None;
    let (resolved, _) = join_beneath(
        &boundary, &boundary, tail, &mut seen, fs, walk, &mut ctx, &mut via,
    );
    (normpath(&resolved), ctx, via)
}

/// The kind of one standing in the stack at a point.
///
/// A cross standing carries a tree of the reading
/// tree and a spelling reaching its point continues
/// in that tree, a graft of slice 44 and a binding of
/// slice 45 alike. A shadow standing carries no tree
/// of the reading tree, standing for a mounted
/// filesystem the trace text cannot name, and a
/// spelling settling under it names nothing there.
#[derive(Debug, Clone, Copy, PartialEq)]
enum StandingKind {
    Cross,
    Shadow,
}

/// One standing in the stack at a point, of slice 44
/// and slice 45 together.
///
/// The point is the settled host path the standing
/// stands on, the tree is the settled host path a
/// crossing continues in, for a shadow the sentinel
/// path that stands for its unnamed tree, and the
/// carry is the root of the tree the point stands in,
/// the directory the call that rooted that tree set,
/// a crossing standing judged only in the tree that
/// carries the point. The file mark stands on a
/// binding whose point names a file, which judges
/// that spelling and no step below it under S45-3.
/// The judging world is the identifier of the binding
/// whose copied world the standing stands in, no
/// identifier standing for the standings the process
/// set in its direct world, and the inside world is
/// the identifier a crossing of the standing stands
/// in from there, a binding's own identifier for a
/// binding and its judging world for a graft, so the
/// copies a recursive binding makes can be told from
/// the standings they copy. The identifier of the
/// standing itself stands last, every standing
/// carrying a fresh one from the counter the set
/// keeps, so a binding's copies name their maker
/// after a move carries the binding to a new point.
#[derive(Debug, Clone)]
struct Standing {
    point: String,
    tree: String,
    carry: String,
    kind: StandingKind,
    file: bool,
    judge_via: Option<u64>,
    inside_via: Option<u64>,
    id: u64,
}

/// The mount standing of one process, the stack of
/// standings its pivot_root and mount lines set and
/// its umount2 lines drop, of slice 44 and slice 45
/// together.
///
/// The standings stand in the order their calls set
/// them, a later call stacking a standing on a point
/// a standing already names with the newer mount
/// shadowing the older whole, so the stack at a point
/// is read from its newest end and the top standing
/// there judges every spelling that reaches the
/// point under S45-7. The detached roots are the
/// trees of the standings an umount2 line dropped,
/// standing as floors for the bases the drop left
/// inside them under S44-6, a parent step at a
/// detached root settling as standing at it once the
/// mount that carried the crossing is gone.
#[derive(Clone, Default)]
struct MountStanding {
    standings: Vec<Standing>,
    detached: Vec<String>,
    next_id: u64,
}

impl MountStanding {
    /// Whether no standing and no detached floor stands.
    ///
    /// The one emptiness test the settlement sites
    /// consult, standing in place of the spellings
    /// the earlier slices wrote out at each site.
    fn is_empty(&self) -> bool {
        self.standings.is_empty() && self.detached.is_empty()
    }

    /// Take the next standing identifier of the set.
    fn fresh_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    /// The top standing at one point in one world.
    ///
    /// The newest standing whose point and carry and
    /// judging world are the ones named, the standing
    /// a spelling reaching that point in that world
    /// is judged by, or nothing where no standing
    /// stands at that point in that world.
    fn top_at(&self, point: &str, carry: &str, via: Option<u64>) -> Option<&Standing> {
        self.standings
            .iter()
            .rev()
            .find(|entry| entry.point == point && entry.carry == carry && entry.judge_via == via)
    }

    /// The sentinel path standing for a shadow's tree.
    ///
    /// The sentinel is spelled from the shadow's
    /// point under a control character no path of the
    /// reading tree carries, so a settlement landing
    /// on it names no file of the reading tree on any
    /// filesystem the parse reads.
    fn shadow_tree(point: &str) -> String {
        format!("\u{1}blindgate-shadow\u{1}{point}")
    }

    /// Whether a settled path stands under a shadow.
    ///
    /// A path stands under a shadow where it is the
    /// sentinel of a standing shadow or stands inside
    /// that sentinel, the landing a settlement
    /// through the shadow produced, which names no
    /// file of the reading tree under S45-4. A settled
    /// path the lexical settlement has rooted at the
    /// slash stands under the shadow the same way, the
    /// rooted spelling of a sentinel naming the same
    /// landing the sentinel names.
    fn stands_under_shadow(&self, path: &str) -> bool {
        self.shadow_landing(path).is_some()
    }

    /// The sentinel a settled path stands under, where
    /// one stands.
    ///
    /// The sentinel stands as the recording form of a
    /// landing under a shadow, the form a settlement
    /// from the landing starts from, standing beside
    /// the rooted spelling the lexical settlement
    /// gives the same landing.
    fn shadow_landing(&self, path: &str) -> Option<String> {
        let rooted = format!("/{}", path.trim_start_matches('/'));
        self.standings
            .iter()
            .filter(|entry| entry.kind == StandingKind::Shadow)
            .find(|entry| {
                let sentinel = format!("/{}", entry.tree.trim_start_matches('/'));
                rooted == sentinel || is_within(&rooted, &sentinel)
            })
            .map(|entry| entry.tree.clone())
    }
}

/// The reading a settlement walk makes of the graft
/// standing, with the walk's own switches.
///
/// The restart names the directory an absolute symlink
/// target restarts at where one stands apart from the
/// walk's own root, the namespace root of the process.
/// The end crossing switch stands open on every
/// reading but the unmount target's, whose last step
/// comes to rest at the point it names rather than in
/// the tree the point carries. The link switch stands
/// open but where a resolve rule bars symlink
/// traversal, the crossings still standing there
/// because the bar binds links and not mounts.
struct Walk<'a> {
    standing: &'a MountStanding,
    restart: Option<&'a str>,
    cross_at_end: bool,
    follow_links: bool,
}

impl<'a> Walk<'a> {
    fn plain(standing: &'a MountStanding) -> Walk<'a> {
        Walk {
            standing,
            restart: None,
            cross_at_end: true,
            follow_links: true,
        }
    }
}

/// Settle a position standing under a shadow onto
/// the shadow's sentinel, where one stands over it.
///
/// The shadow a position stands under is the top
/// standing at its point in the world the walk stands
/// in, a shadow covered at its own point by a later
/// standing intercepting nothing beneath that
/// standing. Returns the rewritten position with the
/// context standing at the sentinel, or the position
/// unchanged where no shadow stands over it.
fn shadow_cover(
    standing: &MountStanding,
    path: &str,
    ctx: &mut String,
    via: Option<u64>,
) -> String {
    let mut best: Option<&Standing> = None;
    for entry in &standing.standings {
        if entry.kind != StandingKind::Shadow || entry.carry != *ctx || entry.judge_via != via {
            continue;
        }
        if path == entry.point || !is_within(path, &entry.point) {
            continue;
        }
        if standing
            .top_at(&entry.point, &entry.carry, entry.judge_via)
            .map(|top| top.id)
            != Some(entry.id)
        {
            continue;
        }
        if best.is_none_or(|held| entry.point.len() > held.point.len()) {
            best = Some(entry);
        }
    }
    match best {
        Some(entry) => {
            let rewritten = format!("{}{}", entry.tree, &path[entry.point.len()..]);
            *ctx = entry.tree.clone();
            rewritten
        }
        None => path.to_string(),
    }
}

/// The crossing a step arriving at a path makes.
///
/// The walk carries the root of the tree it stands in
/// as its context and the world it judges in beside
/// it, and an arrival at a point crosses into the
/// tree the top standing there stands for only where
/// the standing's carry is that context and its
/// judging world is the walk's world, the arrival
/// standing in the tree that carries the point and in
/// the world that standing judges in. An arrival
/// standing in any other tree or world names a plain
/// directory of that tree and crosses nothing, so a
/// spelling that reaches the point's own host path
/// again from inside the tree it carries reads the
/// directory standing there, the kernel reading the
/// mount only in the tree that carries it. A file
/// standing crosses only where the step is the
/// spelling's last, judging that spelling and no step
/// below it under S45-3. A shadow standing at the
/// point turns the arrival aside onto its sentinel,
/// and a landing below a point the walk never stepped
/// on settles under a shadow standing over it the
/// same way, the spelling settling under a shadow
/// naming no file of the reading tree under S45-4.
/// The step that comes to rest at the point it names
/// crosses nothing and is turned aside by nothing,
/// standing at the position itself. Returns the
/// landing the step stands on from there, the context
/// and the world standing updated in place.
fn standing_arrival(
    standing: &MountStanding,
    path: &str,
    at_end: bool,
    final_step: bool,
    ctx: &mut String,
    via: &mut Option<u64>,
) -> String {
    if at_end {
        return path.to_string();
    }
    if let Some(entry) = standing.top_at(path, ctx, *via) {
        match entry.kind {
            StandingKind::Shadow => {
                let sentinel = entry.tree.clone();
                *ctx = sentinel.clone();
                return sentinel;
            }
            StandingKind::Cross => {
                if entry.file && !final_step {
                    return path.to_string();
                }
                let landing = entry.tree.clone();
                *ctx = landing.clone();
                *via = entry.inside_via;
                return landing;
            }
        }
    }
    shadow_cover(standing, path, ctx, *via)
}

/// The standing whose tree a step climbing out of a
/// crossed tree departs from, where the walk stands
/// in that tree, or nothing where the step departs no
/// crossed tree the walk stands in.
///
/// The departure is read from the newest end, and the
/// world the walk stands in from there is the world
/// the standing judges in, the world outside the tree
/// it carries.
fn standing_departure<'a>(
    standing: &'a MountStanding,
    path: &str,
    ctx: &str,
) -> Option<&'a Standing> {
    standing
        .standings
        .iter()
        .rev()
        .find(|entry| entry.kind == StandingKind::Cross && entry.tree == path && *ctx == entry.tree)
}

/// Whether a parent step at a path settles as
/// standing at it.
///
/// The floor rule of the detached roots under S44-6
/// stands for the trees of dropped standings and for
/// a shadow's sentinel alike, a base left standing in
/// a tree whose crossing is gone or whose tree the
/// trace text cannot name settling on from its
/// landing with a parent step at that root settling
/// as standing at it.
fn standing_floor(standing: &MountStanding, path: &str) -> bool {
    standing.detached.iter().any(|floor| floor == path)
        || standing
            .standings
            .iter()
            .any(|entry| entry.kind == StandingKind::Shadow && entry.tree == path)
}

/// Settle a position a step arrives at, crossing into
/// a crossed tree where the arrival names a point the
/// walk's context and world carry, and standing at
/// the position itself where the step is the walk's
/// last and the reading names its rest there.
fn arrive(
    path: String,
    at_end: bool,
    final_step: bool,
    walk: &Walk,
    ctx: &mut String,
    via: &mut Option<u64>,
) -> String {
    standing_arrival(walk.standing, &path, at_end, final_step, ctx, via)
}

#[allow(clippy::too_many_arguments)]
fn join_beneath(
    boundary: &str,
    path: &str,
    rest: &str,
    seen: &mut HashMap<String, Option<String>>,
    fs: &dyn TraceFs,
    walk: &Walk,
    ctx: &mut String,
    via: &mut Option<u64>,
) -> (String, bool) {
    let mut rest = rest;
    let mut path = path.to_string();
    if let Some(stripped) = rest.strip_prefix('/') {
        rest = stripped;
        path = boundary.to_string();
        *ctx = boundary.to_string();
    }
    // The position the walk starts from stands judged
    // as a step arriving there stands, a base standing
    // on a point crossing as a spelling naming the
    // point crosses and a base standing under a shadow
    // settling under it, where steps remain to be
    // taken from it.
    let rest_inert = rest.split('/').all(|part| part.is_empty() || part == ".");
    path = standing_arrival(walk.standing, &path, false, rest_inert, ctx, via);
    if !rest_inert {
        path = shadow_cover(walk.standing, &path, ctx, *via);
    }
    while !rest.is_empty() {
        let (name, remainder) = match rest.find('/') {
            Some(index) => (&rest[..index], &rest[index + 1..]),
            None => (rest, ""),
        };
        rest = remainder;
        if name.is_empty() || name == "." {
            continue;
        }
        // The last moving step of the walk, a trailing
        // run of inert components moving nothing.
        let final_step = rest.split('/').all(|part| part.is_empty() || part == ".");
        let at_end = !walk.cross_at_end && final_step;
        if name == ".." {
            if path != boundary {
                if let Some(entry) = standing_departure(walk.standing, &path, ctx) {
                    // A step taken at a crossed tree's root
                    // crosses back to the point's place in
                    // the tree that carries it, in the
                    // world that standing judges in.
                    let point = entry.point.clone();
                    let carry = entry.carry.clone();
                    let world = entry.judge_via;
                    path = parent_spelling(&point);
                    *ctx = carry;
                    *via = world;
                    path = standing_arrival(walk.standing, &path, false, final_step, ctx, via);
                } else if standing_floor(walk.standing, &path) && *ctx == path {
                    // A parent step at a detached tree's
                    // root settles as standing at it, the
                    // crossing the mount carried being
                    // gone (S44-6).
                } else {
                    let stepped = parent_spelling(&path);
                    path = arrive(stepped, at_end, final_step, walk, ctx, via);
                    // The boundary clamp of the standing
                    // walk binds only a step taken inside
                    // the boundary's own tree, the context
                    // standing at the boundary there,
                    // exactly as it binds where no standing
                    // stands.
                    if *ctx == boundary && path != boundary && !is_within(&path, boundary) {
                        path = boundary.to_string();
                    }
                }
            }
            continue;
        }
        let newpath = posix_join(&path, name);
        if walk.follow_links {
            if let Some(raw_target) = fs.read_link(&newpath) {
                match seen.get(&newpath) {
                    Some(Some(resolved)) => {
                        let resolved = resolved.clone();
                        path = arrive(resolved, at_end, final_step, walk, ctx, via);
                        continue;
                    }
                    Some(None) => return (posix_join(&newpath, rest), false),
                    None => {}
                }
                seen.insert(newpath.clone(), None);
                let target = slash_fold(&raw_target);
                // An absolute target restarts at the
                // restart root the walk carries, the
                // namespace root of the process, its own
                // context standing as that root's tree and
                // its world standing as the direct world,
                // and a relative target settles from the
                // directory the link stands in, in the
                // world the walk stands in there.
                let (start, start_ctx, start_via, tail) =
                    if let Some(tail) = target.strip_prefix('/') {
                        let root = walk.restart.unwrap_or(boundary);
                        (root.to_string(), root.to_string(), None, tail.to_string())
                    } else {
                        (path.clone(), ctx.clone(), *via, target.clone())
                    };
                let mut sub_ctx = start_ctx;
                let mut sub_via = start_via;
                let (resolved, ok) = join_beneath(
                    boundary,
                    &start,
                    &tail,
                    seen,
                    fs,
                    walk,
                    &mut sub_ctx,
                    &mut sub_via,
                );
                if !ok {
                    return (posix_join(&resolved, rest), false);
                }
                seen.insert(newpath, Some(resolved.clone()));
                *ctx = sub_ctx;
                *via = sub_via;
                path = arrive(resolved, at_end, final_step, walk, ctx, via);
                continue;
            }
        }
        path = arrive(newpath, at_end, final_step, walk, ctx, via);
    }
    (path, true)
}

/// Settle one modelled open's path and resolve its landing.
///
/// The settlement stands clamped at the base under
/// RESOLVE_BENEATH, under the base standing as root under
/// RESOLVE_IN_ROOT, an absolute spelling reading as standing
/// under the base there, and where neither stands the
/// settlement is the lexical settlement the standing reading
/// makes. The landing resolves by the bounded walk over
/// the spelling's own components in the order they stand,
/// the walk following no link where RESOLVE_NO_SYMLINKS
/// stands, the recorded success stating that no symlink
/// stood in the traversal, and the standing crossings
/// standing in either walk. Returns the
/// settled absolute spelling and the landing it resolves to.
fn modelled_landing(
    raw_path: &str,
    base: &str,
    rules: ResolveRules,
    fs: &dyn TraceFs,
    walk: &Walk,
) -> (String, String) {
    let (spelled, resolved, _, _) = modelled_landing_full(raw_path, base, rules, fs, walk);
    (spelled, resolved)
}

/// The full form of the modelled landing, standing in
/// the walk's end state beside the landing.
///
/// The context and the world the settlement's walk
/// stands in at its end stand beside the settled
/// spelling and the landing, the standings a
/// settlement at the landing arise under.
fn modelled_landing_full(
    raw_path: &str,
    base: &str,
    rules: ResolveRules,
    fs: &dyn TraceFs,
    walk: &Walk,
) -> (String, String, String, Option<u64>) {
    let spelled = if rules.in_root {
        let rest = raw_path.strip_prefix('/').unwrap_or(raw_path);
        settle_clamped(base, rest)
    } else if rules.beneath {
        settle_clamped(base, raw_path)
    } else if domain_absolute(raw_path) {
        normpath(raw_path)
    } else {
        normpath(&posix_join(base, raw_path))
    };
    let (resolved, end_ctx, end_via) = if rules.no_symlinks {
        // The landing comes from the walk over the
        // spelling's own components with no link followed,
        // the recorded success stating that no symlink
        // stood in the traversal, while the standing
        // crossings still stand in it, the bar of
        // RESOLVE_NO_SYMLINKS binding links and not
        // mounts. Where RESOLVE_BENEATH or RESOLVE_IN_ROOT
        // stands beside it the walk is the bounded walk,
        // clamped at the base as those rules state, and
        // where neither stands the walk is the lexical
        // walk, a parent step climbing as the spelling
        // climbs. The settled spelling above serves the
        // scoping alone.
        let boundary = normpath(base);
        let nofollow = Walk {
            standing: walk.standing,
            restart: walk.restart,
            cross_at_end: walk.cross_at_end,
            follow_links: false,
        };
        if rules.beneath || rules.in_root {
            let mut seen: HashMap<String, Option<String>> = HashMap::new();
            let mut ctx = boundary.clone();
            let mut via = None;
            let (walked, _) = join_beneath(
                &boundary, &boundary, raw_path, &mut seen, fs, &nofollow, &mut ctx, &mut via,
            );
            (normpath(&walked), ctx, via)
        } else {
            settle_spelling_through_grafts_full(base, raw_path, &nofollow, Some(&boundary), fs)
        }
    } else if rules.beneath || rules.in_root {
        // The landing comes from the bounded walk over the
        // spelling's own components, in the order they stand,
        // so a parent step applies to the directory the
        // components standing before it settle in, the link
        // it follows included. The settled spelling above
        // serves the scoping alone.
        let boundary = normpath(base);
        let mut seen: HashMap<String, Option<String>> = HashMap::new();
        let mut ctx = boundary.clone();
        let mut via = None;
        let (walked, _) = join_beneath(
            &boundary, &boundary, raw_path, &mut seen, fs, walk, &mut ctx, &mut via,
        );
        (normpath(&walked), ctx, via)
    } else {
        realpath_beneath_full(&spelled, base, fs, walk)
    };
    (spelled, resolved, end_ctx, end_via)
}

/// Scope a modelled read to the root, on the scoping the
/// standing reading states.
///
/// The pair stands as the standing scoping's pair stands.
/// The first item is the landing relative to the root when
/// the landing stands inside the root, else nothing. The
/// second is the landing itself when the read is an outside
/// read, the settled spelling standing inside the root or
/// hanging from a parent the walk resolves inside it while
/// the landing stands outside. A landing on the root itself
/// or on the base itself names no file and lands in neither
/// item.
fn modelled_scoped(
    spelled: &str,
    resolved: &str,
    root: &str,
    base: &str,
    rules: ResolveRules,
    fs: &dyn TraceFs,
    walk: &Walk,
) -> (Option<String>, Option<String>) {
    // The base the landing stands compared against stands in
    // the landing's own domain, the lexical base where
    // RESOLVE_NO_SYMLINKS recorded one and the resolved base
    // where a symlink following rule stands.
    let base_landing = if rules.no_symlinks {
        normpath(base)
    } else {
        realpath_with_fs(base, fs)
    };
    if resolved == root || resolved == base_landing {
        return (None, None);
    }
    if let Some(relative) = relative_to(resolved, root) {
        return (Some(relative), None);
    }
    let parent = parent_spelling(spelled);
    let parent_resolved = if rules.no_symlinks {
        normpath(&parent)
    } else {
        realpath_beneath(&parent, base, fs, walk)
    };
    if is_within(spelled, root) || is_within(&parent_resolved, root) {
        return (None, Some(resolved.to_string()));
    }
    (None, None)
}

/// Record what one successful modelled open made of a
/// descriptor number, under S32-3 to S32-5.
///
/// The entry names the directory the modelled resolution
/// lands on where that landing stands as a directory on
/// disk, stored beside whether the settled spelling landed
/// inside the root and beside the close on exec flag. Any
/// other successful opening hands the number to something
/// the map does not track, so any earlier entry for the
/// number is dropped, as the standing recording drops it.
#[allow(clippy::too_many_arguments)]
fn record_modelled_descriptor(
    fds: &FdMap,
    spelled: &str,
    resolved: &str,
    root: &str,
    fd: Num,
    cloexec: bool,
    standing: &MountStanding,
    fs: &dyn TraceFs,
) {
    if let Some(sentinel) = standing.shadow_landing(resolved) {
        // A directory recorded under a shadow records
        // the shadow's own landing, a directory no
        // settlement from it can name in the tree,
        // standing in neither set under S45-4.
        fds.borrow_mut().insert(
            fd,
            FdEntry {
                resolved: sentinel,
                inside: false,
                cloexec,
            },
        );
        return;
    }
    if fs.is_dir(resolved) {
        let inside = is_within(spelled, root);
        fds.borrow_mut().insert(
            fd,
            FdEntry {
                resolved: resolved.to_string(),
                inside,
                cloexec,
            },
        );
        return;
    }
    fds.borrow_mut().remove(&fd);
}

/// Return the call name and text of a kept unfinished line.
///
/// An unfinished line is kept when it ends with the unfinished
/// marker, names one of the split calls the parse reassembles,
/// and the shape rules of that call can read the call and its
/// arguments from the half that is present, exactly as they
/// read them on a whole line. The kept text is the line with
/// the marker cut away, ready to be joined to its resumed
/// partner. Anything else returns nothing, and such a line
/// then records nothing, exactly as an unfinished line always
/// has. An unfinished line carrying a spelled return is taken
/// as a half under this same keep rule where the shape rules
/// read it, and records nothing until it is spent.
fn kept_unfinished(line: &str) -> Option<(String, String)> {
    let marker_at = line.find(UNFINISHED_MARKER)?;
    if !line[marker_at + UNFINISHED_MARKER.len()..]
        .trim_matches(is_ws)
        .is_empty()
    {
        return None;
    }
    let prefix = &line[..marker_at];
    let (name, _) = call_name_of(prefix)?;
    let readable = match name {
        "openat" => find_openat(prefix).is_some(),
        "openat2" => find_openat2(prefix).is_some(),
        "open" => match_open(prefix).is_some(),
        "chdir" => keep_chdir(prefix),
        "chroot" => keep_chroot(prefix),
        "pivot_root" => keep_pivot_root(prefix),
        "umount2" => keep_umount2(prefix),
        "fchdir" => keep_number_call(prefix, "fchdir"),
        "close" => keep_number_call(prefix, "close"),
        "close_range" => keep_close_range(prefix),
        "dup" => keep_number_call(prefix, "dup"),
        "dup2" => keep_dup2(prefix),
        "dup3" => keep_dup3(prefix),
        "fcntl" => keep_fcntl(prefix),
        _ => return None,
    };
    if !readable {
        return None;
    }
    Some((name.to_string(), prefix.to_string()))
}

/// Return the reassembled line for a resumed line, else the line.
///
/// A resumed line for one of the split calls spends the
/// unfinished line kept under its own process and its own call
/// name, whether or not the pair judges to anything, and the
/// reassembled line is the kept text joined to the part of the
/// resumed line that follows the resumed marker, which carries
/// the return. A resumed line with nothing kept for it, and
/// any other line, comes back unchanged and is read by the
/// usual branches.
fn spend_resumed(line: &str, pending: &mut HashMap<(PidKey, String), String>) -> String {
    let Some((name, end)) = resumed_marker(line) else {
        return line.to_string();
    };
    if !SPLIT_CALLS.contains(&name) {
        return line.to_string();
    }
    match pending.remove(&(pid_key(line), name.to_string())) {
        Some(prefix) => format!("{prefix}{}", &line[end..]),
        None => line.to_string(),
    }
}

/// Read the resumed marker a line opens with.
///
/// Returns the call name the marker names and the index just
/// after the marker, when the line carries one.
fn resumed_marker(line: &str) -> Option<(&str, usize)> {
    let mut index = prefix_end(line);
    if !line[index..].starts_with("<...") {
        return None;
    }
    index += "<...".len();
    let after_ws = skip_ws(line, index);
    if after_ws == index {
        return None;
    }
    let (name, name_end) = name_at(line, after_ws)?;
    let after_name = skip_ws(line, name_end);
    if after_name == name_end {
        return None;
    }
    if !line[after_name..].starts_with("resumed>") {
        return None;
    }
    Some((name, after_name + "resumed>".len()))
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

/// Find a flags assignment in a text, its flag text.
///
/// The assignment is the word flags hard against an equals
/// sign and a run of flag characters, standing at a word
/// boundary. The closed form also requires the comma that
/// follows the flag list in the printed call.
fn find_flags_assignment(text: &str, closed: bool) -> Option<&str> {
    let bytes = text.as_bytes();
    let mut start = 0;
    while let Some(found) = text[start..].find("flags=") {
        let at = start + found;
        if at == 0 || !is_word_byte(bytes[at - 1]) {
            let run_start = at + "flags=".len();
            let run_end = flag_list_end(text, run_start);
            if run_end > run_start && (!closed || bytes.get(run_end) == Some(&b',')) {
                return Some(&text[run_start..run_end]);
            }
        }
        start = at + 1;
    }
    None
}

/// Read a flags assignment standing at one position.
fn flags_assignment_at(text: &str, index: usize) -> Option<&str> {
    if !text[index..].starts_with("flags=") {
        return None;
    }
    if index > 0 && is_word_byte(text.as_bytes()[index - 1]) {
        return None;
    }
    let run_start = index + "flags=".len();
    let run_end = flag_list_end(text, run_start);
    if run_end == run_start {
        return None;
    }
    Some(&text[run_start..run_end])
}

/// Return the sharing a bar joined flag list names.
///
/// The pair is the descriptor table sharing CLONE_FILES names
/// and the directory state sharing CLONE_FS names, each true
/// only when the flag stands in the list as its own token.
fn sharing_from_flag_text(flag_text: &str) -> (bool, bool) {
    let tokens: Vec<&str> = flag_text
        .split('|')
        .map(|token| token.trim_matches(is_ws))
        .collect();
    (
        tokens.contains(&"CLONE_FILES"),
        tokens.contains(&"CLONE_FS"),
    )
}

/// Return the sharing a whole clone line's flags name.
///
/// Only a clone line carries a flags argument this parse
/// reads. Any other fork call, and a clone line with no
/// readable flags argument, names no sharing.
fn clone_line_sharing(line: &str) -> (bool, bool) {
    match call_name_of(line) {
        Some(("clone", _)) => {}
        _ => return (false, false),
    }
    match find_flags_assignment(line, false) {
        Some(text) => sharing_from_flag_text(text),
        None => (false, false),
    }
}

/// Return the text inside the braces of a clone3 struct.
///
/// The struct argument is the first brace span the call opens
/// with. The output struct strace prints after the arrow is a
/// later span and is never the span returned, and a line whose
/// first argument is a bare pointer has no span at all.
fn clone3_struct_span(line: &str) -> Option<&str> {
    let (name, after) = call_name_of(line)?;
    if name != "clone3" {
        return None;
    }
    let rest = &line[after..];
    let arrow = rest.find("=>");
    let opening = rest.find('{')?;
    if let Some(arrow) = arrow {
        if arrow < opening {
            return None;
        }
    }
    let bytes = rest.as_bytes();
    let mut depth = 0i32;
    let mut index = opening;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&rest[opening + 1..index]);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

/// Return the sharing a whole clone3 line's struct names.
///
/// Only the flags field inside the braces of the struct
/// argument is read, and nowhere else on the line, and only
/// at the top level of the struct, never inside a span the
/// struct itself nests. A clone3 line whose struct is not
/// decoded, or whose span holds no flags field, names no
/// sharing.
fn clone3_line_sharing(line: &str) -> (bool, bool) {
    let Some(span) = clone3_struct_span(line) else {
        return (false, false);
    };
    let bytes = span.as_bytes();
    let mut depth = 0i32;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ if depth == 0 => {
                if let Some(text) = flags_assignment_at(span, index) {
                    return sharing_from_flag_text(text);
                }
            }
            _ => {}
        }
        index += 1;
    }
    (false, false)
}

/// Return the sharing a whole fork line names, by call name.
///
/// A clone names its sharing in its flags argument and a
/// clone3 in the flags field of its struct argument. Every
/// other fork call names no sharing.
fn fork_line_sharing(line: &str, name: &str) -> (bool, bool) {
    match name {
        "clone" => clone_line_sharing(line),
        "clone3" => clone3_line_sharing(line),
        _ => (false, false),
    }
}

/// Return the sharing an unfinished clone line's flags name.
///
/// The half is kept for its flag text alone, and only when the
/// flag list stands complete in the half, closed by the comma
/// that follows it in the printed call. Anything else returns
/// nothing, and the split clone then reads as a copy.
fn kept_clone_half(line: &str) -> Option<(bool, bool)> {
    let marker_at = line.find(UNFINISHED_MARKER)?;
    if !line[marker_at + UNFINISHED_MARKER.len()..]
        .trim_matches(is_ws)
        .is_empty()
    {
        return None;
    }
    let prefix = &line[..marker_at];
    let (name, _) = call_name_of(prefix)?;
    if name != "clone" {
        return None;
    }
    find_flags_assignment(prefix, true).map(sharing_from_flag_text)
}

/// Return the sharing an unfinished clone3 line's flags name.
///
/// The half is kept for its flag text alone, and only when the
/// struct flags list stands complete in the half, closed by
/// the comma or the closing brace that follows it in the
/// printed call. Anything else returns nothing, and the split
/// clone3 then reads as a copy.
fn kept_clone3_half(line: &str) -> Option<(bool, bool)> {
    let marker_at = line.find(UNFINISHED_MARKER)?;
    if !line[marker_at + UNFINISHED_MARKER.len()..]
        .trim_matches(is_ws)
        .is_empty()
    {
        return None;
    }
    let prefix = &line[..marker_at];
    let (name, _) = call_name_of(prefix)?;
    if name != "clone3" {
        return None;
    }
    let opening = prefix.find('{')?;
    if !prefix[opening..].starts_with("{flags=") {
        return None;
    }
    let run_start = opening + "{flags=".len();
    let run_end = flag_list_end(prefix, run_start);
    if run_end == run_start {
        return None;
    }
    match prefix.as_bytes().get(run_end) {
        Some(b',') | Some(b'}') => Some(sharing_from_flag_text(&prefix[run_start..run_end])),
        _ => None,
    }
}

/// Return the number a pid changed tail names, when a line carries one.
///
/// The tail is the marker strace prints when an exec renumbers
/// its process, and it stands at the end of its line with
/// nothing but whitespace behind it.
fn pid_changed_tail(line: &str) -> Option<Num> {
    let needle = "<pid changed to ";
    let mut start = 0;
    while let Some(found) = line[start..].find(needle) {
        let at = start + found;
        if let Some((digits, end)) = digits_at(line, at + needle.len()) {
            if let Some(tail) = line[end..].strip_prefix(" ...>") {
                if tail.trim_matches(is_ws).is_empty() {
                    return Some(parse_number(digits));
                }
            }
        }
        start = at + 1;
    }
    None
}

/// Return the start and completion numbers and name of an exec half.
///
/// A half of an exec family call is kept on its identity
/// alone, the process its line names and the call name,
/// because no reading in this parse consumes the arguments
/// of an exec call and the return of the call stands complete
/// on the resumed half. The split can fall anywhere in the
/// argument text, so no argument shape is required of the
/// half, only that it names one of the exec calls at the call
/// position and ends with one of the two tails strace gives a
/// deferred call of the family, the unfinished marker with
/// nothing standing after it or the pid changed tail that
/// names the number the call completes under. The pair
/// returned is the number the line carries and the number the
/// call completes under, the same number for the unfinished
/// marker spelling, beside the call name the half is kept
/// under. Anything else returns nothing.
fn kept_exec_half(line: &str) -> Option<(PidKey, PidKey, &'static str)> {
    let (name, _) = call_name_of(line)?;
    let call: &'static str = match name {
        "execve" => "execve",
        "execveat" => "execveat",
        _ => return None,
    };
    let starter = pid_key(line);
    if let Some(changed) = pid_changed_tail(line) {
        return Some((starter, Some(changed), call));
    }
    let marker_at = line.find(UNFINISHED_MARKER)?;
    if !line[marker_at + UNFINISHED_MARKER.len()..]
        .trim_matches(is_ws)
        .is_empty()
    {
        return None;
    }
    Some((starter.clone(), starter, call))
}

/// Whether a line ends in the unfinished state.
///
/// The marker position is the first marker the line carries,
/// and the line is unfinished when nothing but whitespace
/// stands behind it.
fn line_is_unfinished(line: &str) -> bool {
    match line.find(UNFINISHED_MARKER) {
        Some(at) => line[at + UNFINISHED_MARKER.len()..]
            .trim_matches(is_ws)
            .is_empty(),
        None => false,
    }
}

/// Whether a line is an exit line for its process.
fn is_exit_line(line: &str) -> bool {
    let rest = &line[prefix_end(line)..];
    let Some(rest) = rest.strip_prefix("+++") else {
        return false;
    };
    let after = skip_ws(rest, 0);
    if after == 0 {
        return false;
    }
    let rest = &rest[after..];
    for word in ["exited", "killed"] {
        if let Some(tail) = rest.strip_prefix(word) {
            return tail
                .chars()
                .next()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        }
    }
    false
}

/// Read a superseded banner, its survivor and starter numbers.
///
/// The banner stands under the leader number and names the
/// number that started the call. A banner standing with no
/// process prefix is not followed and reads as nothing here.
fn superseded_match(line: &str) -> Option<(Num, Num)> {
    let start = skip_ws(line, 0);
    let (first, end) = digits_at(line, start)?;
    let at = skip_ws(line, end);
    if at == end || !line[at..].starts_with("+++") {
        return None;
    }
    let after_marks = skip_ws(line, at + 3);
    if after_marks == at + 3 {
        return None;
    }
    let literal = "superseded by execve in pid";
    if !line[after_marks..].starts_with(literal) {
        return None;
    }
    let digits_from = skip_ws(line, after_marks + literal.len());
    if digits_from == after_marks + literal.len() {
        return None;
    }
    let (second, end) = digits_at(line, digits_from)?;
    let at = skip_ws(line, end);
    if at == end || !line[at..].starts_with("+++") {
        return None;
    }
    Some((parse_number(first), parse_number(second)))
}

struct ForkMatch {
    name: String,
    child: Num,
    resumed: bool,
}

/// Read a fork line, whole form first, then the resumed form.
///
/// A fork line records the child process id as its return,
/// standing at the end of a whole line or behind the closing
/// parenthesis of a resumed one.
fn fork_match(line: &str) -> Option<ForkMatch> {
    if let Some(matched) = fork_whole(line) {
        return Some(matched);
    }
    fork_resumed(line)
}

fn fork_whole(line: &str) -> Option<ForkMatch> {
    let (name, after) = call_name_of(line)?;
    if !matches!(name, "clone" | "clone3" | "fork" | "vfork") {
        return None;
    }
    let closings: Vec<usize> = line
        .match_indices(')')
        .map(|(index, _)| index)
        .filter(|index| *index >= after)
        .collect();
    for index in closings.iter().rev() {
        if let Some(child) = return_tail_value(&line[index + 1..]) {
            return Some(ForkMatch {
                name: name.to_string(),
                child,
                resumed: false,
            });
        }
    }
    None
}

fn fork_resumed(line: &str) -> Option<ForkMatch> {
    let (name, after) = resumed_marker(line)?;
    if !matches!(name, "clone" | "clone3" | "fork" | "vfork") {
        return None;
    }
    let closings: Vec<usize> = line
        .match_indices(')')
        .map(|(index, _)| index)
        .filter(|index| *index >= after)
        .collect();
    for index in closings.iter().rev() {
        let tail = &line[index + 1..];
        let at = skip_ws(tail, 0);
        if tail.as_bytes().get(at) != Some(&b'=') {
            continue;
        }
        if let Some((digits, _)) = digits_at(tail, skip_ws(tail, at + 1)) {
            return Some(ForkMatch {
                name: name.to_string(),
                child: parse_number(digits),
                resumed: true,
            });
        }
    }
    None
}

/// Read the value a whole line tail records after its closing
/// parenthesis, an equals sign and a whole number and nothing
/// else, the return shape a fork line ends with.
fn return_tail_value(text: &str) -> Option<Num> {
    let at = skip_ws(text, 0);
    if text.as_bytes().get(at) != Some(&b'=') {
        return None;
    }
    let (digits, end) = digits_at(text, skip_ws(text, at + 1))?;
    if skip_ws(text, end) != text.len() {
        return None;
    }
    Some(parse_number(digits))
}

/// Read the whole line shape of one of the exec calls.
///
/// Returns the index just after the last closing parenthesis
/// the line carries, the end the greedy call pattern settles
/// on, when the line names the call at its call position and
/// carries a closing parenthesis at all.
fn whole_exec_end(line: &str, wanted: &str) -> Option<usize> {
    let (name, _) = call_name_of(line)?;
    if name != wanted {
        return None;
    }
    line.rfind(')').map(|index| index + 1)
}

/// Return the flags text a matched call region ends with.
///
/// Some whole line patterns end where their flags argument
/// ends without capturing it, the plain open pattern and the
/// dup3 pattern among them. The flags text of such a call is
/// the trailing comma segment of the region its pattern
/// matched, so it is read from that region and the patterns
/// themselves stay the only statements of the call shapes. A
/// region carrying no trailing flags segment yields empty
/// text.
fn argument_flags_text(line: &str, end: usize) -> &str {
    let region = &line[..end];
    let Some(comma) = region.rfind(',') else {
        return "";
    };
    let rest = region[comma + 1..].trim_start_matches(is_ws);
    let run_end = flag_run_end(rest, 0);
    if run_end > 0 && run_end == rest.len() {
        &rest[..run_end]
    } else {
        ""
    }
}

/// Whether a bar joined flags text names the close on exec token
/// as its own token.
fn carries_cloexec(flags_text: &str) -> bool {
    flags_text.split('|').any(|token| token == "O_CLOEXEC")
}

/// One recorded descriptor entry.
///
/// The canonical resolution of the directory the number was
/// opened on, whether the spelled path landed inside the root
/// once its dot segments settle, and whether the entry
/// carries the close on exec flag.
#[derive(Debug, Clone, PartialEq)]
struct FdEntry {
    resolved: String,
    inside: bool,
    cloexec: bool,
}

/// A descriptor map, held in common where a clone shares it.
///
/// The map object is the sharing unit. A process key holds
/// one map, and a sharing fork hands the child key the same
/// map while a copying fork hands it a copy, so a change
/// through either key of a shared map lands for both.
type FdMap = Rc<RefCell<BTreeMap<Num, FdEntry>>>;

/// A directory cell, held in common where a clone shares it.
///
/// The cell is the sharing unit for the directory in force,
/// one directory per cell, moved by chdir and fchdir and
/// seeded by forks under the same sharing rule as the maps.
type CwdCell = Rc<RefCell<String>>;

fn cwd_cell(cwd_by_pid: &mut HashMap<PidKey, CwdCell>, pid: PidKey, root_path: &str) -> CwdCell {
    cwd_by_pid
        .entry(pid)
        .or_insert_with(|| Rc::new(RefCell::new(root_path.to_string())))
        .clone()
}

fn fds_map(fds_by_pid: &mut HashMap<PidKey, FdMap>, pid: PidKey) -> FdMap {
    fds_by_pid
        .entry(pid)
        .or_insert_with(|| Rc::new(RefCell::new(BTreeMap::new())))
        .clone()
}

/// A root cell, held in common where a clone shares it.
///
/// The cell is the sharing unit for the root directory a
/// chroot or pivot_root set for a process, the canonical
/// path the call's name settled to, or nothing while no
/// root change stands for the process. It stands in the
/// filesystem state beside the directory cell and is
/// shared and copied under the same CLONE_FS rule the
/// directory cell follows (S43-2 and S43-4).
type RootCell = Rc<RefCell<Option<String>>>;

fn root_cell(roots_by_pid: &mut HashMap<PidKey, RootCell>, pid: PidKey) -> RootCell {
    roots_by_pid
        .entry(pid)
        .or_insert_with(|| Rc::new(RefCell::new(None)))
        .clone()
}

fn root_standing(roots_by_pid: &HashMap<PidKey, RootCell>, pid: &PidKey) -> Option<String> {
    roots_by_pid.get(pid).and_then(|cell| cell.borrow().clone())
}

/// A mount cell, held in common where a clone shares it.
///
/// The cell is the sharing unit for the mount standing
/// of a process, the standings its pivot_root lines set
/// under S44-2 and its mount lines set under S45-3 to
/// S45-6, standing in one stack across kinds under
/// S45-7, and the roots of the trees its umount2 lines
/// detached under S44-6. It stands in the filesystem
/// state beside the root cell and is shared and copied
/// under the same CLONE_FS rule the root cell follows
/// (S44-7 and S45-8).
type MountCell = Rc<RefCell<MountStanding>>;

fn mount_cell(mounts_by_pid: &mut HashMap<PidKey, MountCell>, pid: PidKey) -> MountCell {
    mounts_by_pid
        .entry(pid)
        .or_insert_with(|| Rc::new(RefCell::new(MountStanding::default())))
        .clone()
}

fn mount_standing(mounts_by_pid: &HashMap<PidKey, MountCell>, pid: &PidKey) -> MountStanding {
    mounts_by_pid
        .get(pid)
        .map(|cell| cell.borrow().clone())
        .unwrap_or_default()
}

/// The context a walk from a base starts in, the root
/// of the tree the base stands in.
///
/// The innermost crossed tree standing over the base
/// answers first, the trees of grafts and bindings and
/// the sentinels of shadows alike, then the innermost
/// detached root standing over it, and the standing
/// root of the process answers where neither stands
/// over the base.
fn mount_context(standing: &MountStanding, base: &str, standing_root: Option<&str>) -> String {
    let mut best: Option<&str> = None;
    for entry in &standing.standings {
        if is_within(base, &entry.tree) && best.is_none_or(|held| entry.tree.len() > held.len()) {
            best = Some(&entry.tree);
        }
    }
    if let Some(tree) = best {
        return tree.to_string();
    }
    let mut best: Option<&str> = None;
    for floor in &standing.detached {
        if is_within(base, floor) && best.is_none_or(|held| floor.len() > held.len()) {
            best = Some(floor);
        }
    }
    if let Some(floor) = best {
        return floor.to_string();
    }
    standing_root.unwrap_or("/").to_string()
}

/// Settle a spelling through the standings standing
/// for a process, from a base the spelling reads
/// against.
///
/// The shared walk runs unbounded at the filesystem
/// root, so a spelling taken from a base standing in a
/// crossed tree crosses at the point in both
/// directions exactly as the bounded walks cross, an
/// absolute spelling and an absolute symlink target
/// alike settling under the standing root of the
/// process, the namespace root its spellings name, and
/// a spelling standing under no standing settles as
/// the canonical resolution settles it. The reading
/// stands only where a standing stands for the
/// process, the callers keeping the standing
/// resolution where none stands.
fn settle_spelling_through_grafts(
    base: &str,
    raw: &str,
    walk: &Walk,
    standing_root: Option<&str>,
    fs: &dyn TraceFs,
) -> String {
    settle_spelling_through_grafts_full(base, raw, walk, standing_root, fs).0
}

/// The full form of the settlement through the
/// standings, standing in the walk's end state beside
/// the landing.
///
/// The context and the world the settlement's walk
/// stands in at its end stand beside the landing it
/// resolves to, the standings a settlement at the
/// landing arise under.
fn settle_spelling_through_grafts_full(
    base: &str,
    raw: &str,
    walk: &Walk,
    standing_root: Option<&str>,
    fs: &dyn TraceFs,
) -> (String, String, Option<u64>) {
    let walk = Walk {
        standing: walk.standing,
        restart: standing_root,
        cross_at_end: walk.cross_at_end,
        follow_links: walk.follow_links,
    };
    let mut seen = HashMap::new();
    if domain_absolute(raw) && raw.starts_with('/') {
        let root = standing_root.unwrap_or("/");
        let mut ctx = root.to_string();
        let mut via = None;
        let (walked, _) = join_beneath(root, root, raw, &mut seen, fs, &walk, &mut ctx, &mut via);
        return (normpath(&walked), ctx, via);
    }
    let mut ctx = mount_context(walk.standing, base, standing_root);
    let mut via = None;
    let (walked, _) = join_beneath("/", base, raw, &mut seen, fs, &walk, &mut ctx, &mut via);
    (normpath(&walked), ctx, via)
}

/// Settle the directory name a root change call or an
/// unmount call or a mount call carries, against the
/// state standing at its line.
///
/// The name reads against the directory in force and
/// against the root state standing at the line, an
/// absolute name under a standing root settling under
/// that root by the bounded walk, a relative name from
/// a directory standing under that root settling by the
/// same bounded walk so a parent step settles as
/// standing at the root, a relative name taken from a
/// directory a standing carries settling through the
/// standings, an absolute name standing while standings
/// stand settling through them the same way, and any
/// other name resolving against the filesystem as it
/// stands. The settlement stands by its settled path
/// even where the directory does not stand at read
/// time, and an empty name settles to nothing. The end
/// crossing switch stands as the caller passes it, open
/// for a root change call and shut for an unmount call,
/// whose target comes to rest at the point it names.
fn settle_root_name(
    name: &str,
    cwd: &str,
    standing_root: Option<&str>,
    standing: &MountStanding,
    cross_at_end: bool,
    fs: &dyn TraceFs,
) -> Option<String> {
    settle_root_name_full(name, cwd, standing_root, standing, cross_at_end, fs)
        .map(|(settled, _, _)| settled)
}

/// The full form of the settlement of a call's name,
/// standing in the walk's end state beside the
/// landing.
///
/// The settled path stands first, and the context and
/// the world the settlement's walk stands in at its
/// end stand beside it, the carry and the judging
/// world a standing arising at the landing stands
/// under. A name no walk settles, resolved against the
/// filesystem as it stands, stands in the world of the
/// standing root of the process, or in the direct
/// world where no root state stands.
fn settle_root_name_full(
    name: &str,
    cwd: &str,
    standing_root: Option<&str>,
    standing: &MountStanding,
    cross_at_end: bool,
    fs: &dyn TraceFs,
) -> Option<(String, String, Option<u64>)> {
    let target = slash_fold(name);
    if target.is_empty() {
        return None;
    }
    let walk = Walk {
        standing,
        restart: None,
        cross_at_end,
        follow_links: true,
    };
    let settled = if domain_absolute(&target) {
        match standing_root {
            Some(base) => {
                let (_, resolved, ctx, via) =
                    modelled_landing_full(&target, base, ROOT_RULES, fs, &walk);
                (resolved, ctx, via)
            }
            None if !standing.is_empty() => {
                settle_spelling_through_grafts_full(cwd, &target, &walk, standing_root, fs)
            }
            None => (
                realpath_with_fs(&target, fs),
                standing_root.unwrap_or("/").to_string(),
                None,
            ),
        }
    } else {
        match standing_root {
            Some(base) if is_within(cwd, base) => {
                let mut seen = HashMap::new();
                let mut ctx = base.to_string();
                let mut via = None;
                let (resolved, _) =
                    join_beneath(base, cwd, &target, &mut seen, fs, &walk, &mut ctx, &mut via);
                (normpath(&resolved), ctx, via)
            }
            _ if !standing.is_empty() => {
                settle_spelling_through_grafts_full(cwd, &target, &walk, standing_root, fs)
            }
            _ => (
                realpath_with_fs(&posix_join(cwd, &target), fs),
                standing_root.unwrap_or("/").to_string(),
                None,
            ),
        }
    };
    Some(settled)
}

/// Drop the copies a dropped standing leaves behind.
///
/// A binding's copies stand in its copied world under
/// its identifier, and copies of copies under theirs,
/// so dropping a standing drops every standing whose
/// judging world names a dropped standing's
/// identifier, until no copy of a dropped standing
/// stands.
fn drop_copies(standing: &mut MountStanding, dropped: &[u64]) {
    let mut dropped: Vec<u64> = dropped.to_vec();
    loop {
        let orphans: Vec<u64> = standing
            .standings
            .iter()
            .filter(|entry| entry.judge_via.is_some_and(|via| dropped.contains(&via)))
            .map(|entry| entry.id)
            .collect();
        if orphans.is_empty() {
            break;
        }
        standing
            .standings
            .retain(|entry| !orphans.contains(&entry.id));
        dropped.extend(orphans);
    }
}

/// Whether a mount line's flags stand in the
/// propagation family alone.
///
/// The family is MS_PRIVATE and MS_SHARED and MS_SLAVE
/// and MS_UNBINDABLE, with MS_REC standing as their
/// recursive modifier and the silent and magic names
/// standing as the inert names honest flag lists
/// carry. A line carrying one of the four and no name
/// outside the family is a propagation change and not
/// a mount, whatever its filesystem type stands as,
/// the kernel keying the propagation path on the flag
/// set alone and refusing the propagation names mixed
/// into a mount making call, so no honest success
/// carries the family beside a mount making name.
fn propagation_only(flags: &[String]) -> bool {
    let mut carries = false;
    for token in flags {
        match token.as_str() {
            "MS_PRIVATE" | "MS_SHARED" | "MS_SLAVE" | "MS_UNBINDABLE" => carries = true,
            "MS_REC" | "MS_SILENT" | "MS_MGC_VAL" => {}
            _ => return false,
        }
    }
    carries
}

/// Judge one mount line with a recorded success, under
/// S45-3 to S45-6.
///
/// The flag decision stands in the order the
/// obligations state it. A line whose flags carry
/// MS_REMOUNT arises nothing and moves nothing, the
/// remount standing first because the captures print
/// it standing on bind lines of its own in the
/// bubblewrap sequence. A line whose flags carry
/// MS_BIND arises a binding at its target's
/// settlement carrying its source's settlement as the
/// tree it stands for, with the copies of S45-3 where
/// MS_REC stands beside the bind. A line whose flags
/// carry MS_MOVE moves the top standing at its source
/// settlement to its target settlement. A line whose
/// flags stand in the propagation family alone moves
/// no standing and arises none, whatever its
/// filesystem type stands as. A line in none of those
/// shapes whose filesystem type stands as a name
/// arises a shadow at its target's settlement, and
/// every other line moves no standing under S45-5.
/// The settlements are made in the state
/// standing at the line, the source settled the way a
/// root change call's judged argument settles,
/// crossing at its own end, and the target settled
/// the way an unmount target settles, coming to rest
/// at the point it names, the carry and the judging
/// world of an arising standing standing as its
/// target settlement leaves them.
#[allow(clippy::too_many_arguments)]
fn judge_mount_line(
    source: Option<String>,
    target: Option<String>,
    fstype: MountType,
    flags: &[String],
    pid: PidKey,
    cwd_by_pid: &mut HashMap<PidKey, CwdCell>,
    roots_by_pid: &mut HashMap<PidKey, RootCell>,
    mounts_by_pid: &mut HashMap<PidKey, MountCell>,
    root_path: &str,
    fs: &dyn TraceFs,
) {
    let has = |name: &str| flags.iter().any(|token| token == name);
    if has("MS_REMOUNT") {
        return;
    }
    let cwd = cwd_cell(cwd_by_pid, pid.clone(), root_path)
        .borrow()
        .clone();
    let standing_root = root_standing(roots_by_pid, &pid);
    let mounting = mount_standing(mounts_by_pid, &pid);
    if has("MS_BIND") {
        let (Some(source), Some(target)) = (source, target) else {
            return;
        };
        let Some((tree, _, _)) =
            settle_root_name_full(&source, &cwd, standing_root.as_deref(), &mounting, true, fs)
        else {
            return;
        };
        let Some((point, carry, judge_via)) = settle_root_name_full(
            &target,
            &cwd,
            standing_root.as_deref(),
            &mounting,
            false,
            fs,
        ) else {
            return;
        };
        let cell = mount_cell(mounts_by_pid, pid);
        let mut standing = cell.borrow_mut();
        let id = standing.fresh_id();
        if standing.stands_under_shadow(&tree) {
            // A binding whose source settles on or under
            // a shadow carries a tree the trace text
            // cannot name, the mounted filesystem
            // standing at its point in the kernel with
            // its files standing nowhere in the reading
            // tree, and it judges as the shadow judges
            // under S45-4. The file rule may not state
            // its mark here, the sentinel the source
            // settled to standing as no directory on
            // disk, a step below the point falling back
            // to the carrying tree and crediting a file
            // the run never read.
            let tree = MountStanding::shadow_tree(&point);
            standing.standings.push(Standing {
                point: point.clone(),
                tree,
                carry,
                kind: StandingKind::Shadow,
                file: false,
                judge_via,
                inside_via: None,
                id,
            });
            return;
        }
        let file = !fs.is_dir(&tree);
        standing.standings.push(Standing {
            point: point.clone(),
            tree: tree.clone(),
            carry,
            kind: StandingKind::Cross,
            file,
            judge_via,
            inside_via: Some(id),
            id,
        });
        if has("MS_REC") {
            // The standings standing in the source tree
            // at the line stand copied at the points the
            // same steps name under the target, which in
            // the standing's own holding are the points
            // they already stand at, read in the copied
            // world the binding opens. Each copy names
            // its maker in its judging world, a copy of a
            // binding opening a copied world of its own
            // under its fresh identifier.
            let snapshot: Vec<Standing> = standing
                .standings
                .iter()
                .filter(|entry| {
                    entry.id != id && entry.point != tree && is_within(&entry.point, &tree)
                })
                .cloned()
                .collect();
            let mut relabel: HashMap<u64, u64> = HashMap::new();
            for entry in &snapshot {
                let copy_id = standing.fresh_id();
                relabel.insert(entry.id, copy_id);
            }
            let mut copies: Vec<Standing> = Vec::new();
            for entry in &snapshot {
                let copy_id = relabel[&entry.id];
                let judge = match entry.judge_via {
                    None => Some(id),
                    Some(old) => Some(relabel.get(&old).copied().unwrap_or(id)),
                };
                let inside =
                    if entry.kind == StandingKind::Cross && entry.inside_via == Some(entry.id) {
                        Some(copy_id)
                    } else {
                        judge
                    };
                copies.push(Standing {
                    point: entry.point.clone(),
                    tree: entry.tree.clone(),
                    carry: tree.clone(),
                    kind: entry.kind,
                    file: entry.file,
                    judge_via: judge,
                    inside_via: inside,
                    id: copy_id,
                });
            }
            standing.standings.extend(copies);
        }
        return;
    }
    if has("MS_MOVE") {
        let (Some(source), Some(target)) = (source, target) else {
            return;
        };
        let Some((source_point, source_ctx, source_via)) = settle_root_name_full(
            &source,
            &cwd,
            standing_root.as_deref(),
            &mounting,
            false,
            fs,
        ) else {
            return;
        };
        let Some((target_point, target_carry, _)) = settle_root_name_full(
            &target,
            &cwd,
            standing_root.as_deref(),
            &mounting,
            false,
            fs,
        ) else {
            return;
        };
        let cell = mount_cell(mounts_by_pid, pid);
        let mut standing = cell.borrow_mut();
        let at = standing
            .standings
            .iter()
            .rposition(|entry| {
                entry.point == source_point
                    && entry.carry == source_ctx
                    && entry.judge_via == source_via
            })
            .or_else(|| {
                standing
                    .standings
                    .iter()
                    .rposition(|entry| entry.point == source_point)
            });
        if let Some(at) = at {
            let mut entry = standing.standings.remove(at);
            entry.point = target_point;
            entry.carry = target_carry;
            standing.standings.push(entry);
        }
        return;
    }
    if propagation_only(flags) {
        // A propagation change moves no tree standing
        // and arises none of its own, whatever its
        // filesystem type stands as, the no standing
        // rule of S45-5 keying on the propagation only
        // flag set as the kernel keys it.
        return;
    }
    if let MountType::Name = fstype {
        let Some(target) = target else {
            return;
        };
        let Some((point, carry, judge_via)) = settle_root_name_full(
            &target,
            &cwd,
            standing_root.as_deref(),
            &mounting,
            false,
            fs,
        ) else {
            return;
        };
        let cell = mount_cell(mounts_by_pid, pid);
        let mut standing = cell.borrow_mut();
        let id = standing.fresh_id();
        let tree = MountStanding::shadow_tree(&point);
        standing.standings.push(Standing {
            point,
            tree,
            carry,
            kind: StandingKind::Shadow,
            file: false,
            judge_via,
            inside_via: None,
            id,
        });
    }
}

/// Set the root state of one process from the directory
/// name a root change call carries (S43-2).
///
/// The state stands as the canonical resolution of the
/// directory the name lands on under the settlement
/// the shared name reading makes, standing by its
/// settled path even where the directory does not
/// stand at read time.
fn set_root_state(
    roots_by_pid: &mut HashMap<PidKey, RootCell>,
    pid: PidKey,
    name: &str,
    cwd: &str,
    standing: &MountStanding,
    fs: &dyn TraceFs,
) {
    let root = root_standing(roots_by_pid, &pid);
    if let Some(settled) = settle_root_name(name, cwd, root.as_deref(), standing, true, fs) {
        *root_cell(roots_by_pid, pid).borrow_mut() = Some(settled);
    }
}

/// Record what one successful open made of a descriptor number.
///
/// When the opened path resolves to a directory standing on
/// disk, the number names that directory in the map, stored
/// as its canonical resolution beside whether the spelled
/// path landed inside the root once its dot segments settle,
/// and beside whether the entry carries the close on exec
/// flag. A relative spelling taken from a base standing
/// under a standing root settles under that root's clamp,
/// the standing S43-3 states for the reading side, so the
/// directory the number names is the directory the kernel
/// settled it on, and a relative spelling taken from a
/// base a graft standing carries settles through the
/// grafts under S44-3. Any other successful opening hands
/// the number to something the map does not track, so any
/// earlier entry for the number is dropped.
#[allow(clippy::too_many_arguments)]
fn record_opened_descriptor(
    fds: &FdMap,
    raw_path: &str,
    base: &str,
    root: &str,
    fd: Num,
    cloexec: bool,
    standing_root: Option<&str>,
    standing: &MountStanding,
    fs: &dyn TraceFs,
) {
    let raw_path = slash_fold(raw_path);
    if !raw_path.is_empty() {
        let (spelled, resolved) = if domain_absolute(&raw_path) {
            let resolved = if standing.is_empty() {
                realpath_with_fs(&raw_path, fs)
            } else {
                settle_spelling_through_grafts(
                    base,
                    &raw_path,
                    &Walk::plain(standing),
                    standing_root,
                    fs,
                )
            };
            (raw_path.clone(), resolved)
        } else {
            match standing_root {
                Some(boundary) if is_within(base, boundary) => settle_relative_under_root(
                    base,
                    boundary,
                    &raw_path,
                    fs,
                    &Walk::plain(standing),
                ),
                _ if !standing.is_empty() => {
                    let spelled = posix_join(base, &raw_path);
                    let resolved = settle_spelling_through_grafts(
                        base,
                        &raw_path,
                        &Walk::plain(standing),
                        standing_root,
                        fs,
                    );
                    (spelled, resolved)
                }
                _ => {
                    let spelled = posix_join(base, &raw_path);
                    let resolved = realpath_with_fs(&spelled, fs);
                    (spelled, resolved)
                }
            }
        };
        if let Some(sentinel) = standing.shadow_landing(&resolved) {
            // A directory recorded under a shadow records
            // the shadow's own landing, a directory no
            // settlement from it can name in the tree,
            // standing in neither set under S45-4.
            fds.borrow_mut().insert(
                fd,
                FdEntry {
                    resolved: sentinel,
                    inside: false,
                    cloexec,
                },
            );
            return;
        }
        if fs.is_dir(&resolved) {
            let written = normpath(&spelled);
            let inside = is_within(&written, root);
            fds.borrow_mut().insert(
                fd,
                FdEntry {
                    resolved,
                    inside,
                    cloexec,
                },
            );
            return;
        }
    }
    fds.borrow_mut().remove(&fd);
}

/// Give the target number whatever the source number names.
///
/// A recorded source hands its directory entry to the target,
/// with the close on exec flag the creating call gives its
/// product. An unrecorded source leaves the target naming
/// the same untracked thing, so any earlier entry for the
/// target is dropped.
fn copy_descriptor(fds: &FdMap, source: Num, target: Num, cloexec: bool) {
    let entry = fds.borrow().get(&source).cloned();
    let mut map = fds.borrow_mut();
    match entry {
        Some(entry) => {
            map.insert(
                target,
                FdEntry {
                    resolved: entry.resolved,
                    inside: entry.inside,
                    cloexec,
                },
            );
        }
        None => {
            map.remove(&target);
        }
    }
}

/// Set the close on exec flag of one recorded entry.
///
/// The entry keeps the directory it names and the inside fact
/// it carries, and only its flag changes, standing when the
/// bar joined tokens of the value name FD_CLOEXEC. A number
/// that holds no entry is left alone, so the call creates
/// nothing and adopts nothing.
fn reflag_descriptor(fds: &FdMap, number: Num, flags_text: &str) {
    let mut map = fds.borrow_mut();
    if let Some(entry) = map.get_mut(&number) {
        entry.cloexec = flags_text.split('|').any(|token| token == "FD_CLOEXEC");
    }
}

/// Forget every entry of a descriptor map that carries the flag.
///
/// A successful exec closes the flagged handles of its
/// process, so the entries that carry the close on exec flag
/// are removed from the map the process holds, in a shared
/// map for both processes that hold it, and every other
/// entry stands.
fn close_flagged_entries(fds: &FdMap) {
    let mut map = fds.borrow_mut();
    let flagged: Vec<Num> = map
        .iter()
        .filter(|(_, entry)| entry.cloexec)
        .map(|(number, _)| number.clone())
        .collect();
    for number in flagged {
        map.remove(&number);
    }
}

/// Forget every entry of a descriptor map in a range.
///
/// A successful close_range closes the descriptors from its
/// first argument to its last, both standings counted, so
/// the entries whose numbers stand in that range are removed
/// and every entry outside it stands.
fn forget_range(fds: &FdMap, first: &Num, last: &Num) {
    let mut map = fds.borrow_mut();
    let doomed: Vec<Num> = map
        .keys()
        .filter(|number| first <= number && number <= &last)
        .cloned()
        .collect();
    for number in doomed {
        map.remove(&number);
    }
}

/// Flag every entry of a descriptor map in a range.
///
/// The cloexec form of close_range closes nothing at the
/// call itself and sets the close on exec flag on the
/// descriptors in its range instead, so each entry in the
/// range gains the flag and stands until a successful exec
/// closes it under the standing exec rule.
fn flag_range(fds: &FdMap, first: &Num, last: &Num) {
    let mut map = fds.borrow_mut();
    for (number, entry) in map.iter_mut() {
        if first <= number && number <= last {
            entry.cloexec = true;
        }
    }
}

/// Move the state of a starting process under a survivor key.
///
/// From the banner onward the state under the survivor number
/// is the state the starting number held, adopted standing in
/// common with it and not copied. A starting number holding
/// no state yet hands the survivor a fresh map and a fresh
/// cell at the root.
fn adopt_starter_state(
    cwd_by_pid: &mut HashMap<PidKey, CwdCell>,
    fds_by_pid: &mut HashMap<PidKey, FdMap>,
    roots_by_pid: &mut HashMap<PidKey, RootCell>,
    mounts_by_pid: &mut HashMap<PidKey, MountCell>,
    survivor: PidKey,
    starter: PidKey,
    root_path: &str,
) {
    let fds = match fds_by_pid.get(&starter) {
        Some(map) => map.clone(),
        None => Rc::new(RefCell::new(BTreeMap::new())),
    };
    fds_by_pid.insert(survivor.clone(), fds);
    let cell = match cwd_by_pid.get(&starter) {
        Some(cell) => cell.clone(),
        None => Rc::new(RefCell::new(root_path.to_string())),
    };
    cwd_by_pid.insert(survivor.clone(), cell);
    let root_cell = match roots_by_pid.get(&starter) {
        Some(cell) => cell.clone(),
        None => Rc::new(RefCell::new(None)),
    };
    roots_by_pid.insert(survivor.clone(), root_cell);
    let mount_cell = match mounts_by_pid.get(&starter) {
        Some(cell) => cell.clone(),
        None => Rc::new(RefCell::new(MountStanding::default())),
    };
    mounts_by_pid.insert(survivor, mount_cell);
}

/// Clear the halves and links one process key carried.
///
/// An exit line clears the halves and links its own process
/// carried and any link naming it, and a fork seeding clears
/// the same holdings under the child number it seeds.
fn clear_process_links(
    key: PidKey,
    pending: &mut HashMap<(PidKey, String), String>,
    clone_halves: &mut HashMap<(PidKey, String), (bool, bool)>,
    exec_halves: &mut HashMap<(PidKey, String), PidKey>,
    exec_links: &mut HashMap<PidKey, PidKey>,
) {
    pending.retain(|(pid, _), _| *pid != key);
    clone_halves.remove(&(key.clone(), "clone".to_string()));
    clone_halves.remove(&(key.clone(), "clone3".to_string()));
    exec_halves.remove(&(key.clone(), "execve".to_string()));
    exec_halves.remove(&(key.clone(), "execveat".to_string()));
    exec_links.remove(&key);
    exec_links.retain(|_, value| *value != key);
}

fn absolute_root(root: &Path) -> String {
    let text = slash_fold(&root.to_string_lossy());
    if domain_absolute(&text) {
        return text;
    }
    let cwd = std::env::current_dir()
        .map(|path| slash_fold(&path.to_string_lossy()))
        .unwrap_or_else(|_| "/".to_string());
    let base = cwd.trim_end_matches('/');
    if text.is_empty() || text == "." {
        if base.is_empty() {
            "/".to_string()
        } else {
            base.to_string()
        }
    } else {
        format!("{base}/{text}")
    }
}

/// Return the read set and the outside reads found in a log text.
///
/// The read set is the sorted list of resolved paths inside the
/// root. The outside reads are the sorted list of resolved
/// absolute paths that landed outside the root. When the shape
/// switch holds, a non empty text with no recognizable strace
/// line is refused before any read set is built.
///
/// The reading is the trace reading whole, the slice 1 reading
/// as the later fixes amended it and the state machinery this
/// slice adds. Directory state is tracked while the lines are
/// read. An exit line drops the directory state and the
/// descriptor map standing under its process's key beside the
/// halves and links it already cleared, so a number the kernel
/// hands to a later tenant reads with fresh state, while a
/// holding another process shares stands under that process's
/// key untouched. An exit line standing while an exec half
/// is kept under its process is the exec's own dance and drops
/// no map, as the amendment on the slice 16 obligations
/// states. Every process starts at the root, a chdir line with a
/// recorded success moves the directory of its own process from
/// that line onward, and a fork the trace records seeds the
/// child with the directory and the descriptor map its parent
/// held at that line, held in common with the parent when the
/// flags the fork line prints carry CLONE_FILES for the map or
/// CLONE_FS for the directory, whether those flags stand in a
/// clone flags argument or in the flags field of a decoded
/// clone3 struct, and copied otherwise. Descriptor state is
/// tracked beside it. A root state stands in the filesystem
/// state beside the directory state, set by a chroot or
/// pivot_root line with a recorded success to the canonical
/// resolution of the directory the call names, the name read
/// against the directory in force and the root state standing
/// at that line, shared and copied under the same CLONE_FS
/// rule as the directory state and dropped at the same exit
/// line, and an absolute spelling read while one stands is
/// judged by its settlement under it. A graft standing
/// stands beside the root state for each process, set at a
/// pivot_root line with a recorded success from the second
/// argument settled in the state standing before the call
/// where that landing stands under the directory the first
/// argument settles to and below it, each graft a pair of
/// settled host paths, the point the replaced root stands
/// mounted on and the tree the replaced root settles to,
/// and the shared settlement walk consults the standing at
/// every crossing in both directions, a step reaching a
/// graft point continuing in the grafted tree and a step
/// climbing to a grafted tree's root crossing back to the
/// point's place in the tree that carries it. A later pivot
/// whose first argument settles to a grafted tree's root
/// spends that graft, and an umount2 line with a recorded
/// success naming a graft point drops it, and the standing
/// is shared and copied under the same CLONE_FS rule as the
/// root state, adopted at starter lines in common with it,
/// dropped at the same exit line, and unmoved by an exec
/// line. A mount line with a recorded success stands in
/// the same standing under slice 45, a binding arising at
/// its target for a bind line carrying the tree its
/// source settles to, a shadow arising at its target for
/// a line whose filesystem type stands as a name and
/// whose flags carry neither bind nor move, a move
/// carrying the top standing at its source to its
/// target, the standings at a point standing in one
/// stack across kinds with the top judging, an umount2
/// line dropping the top standing at the point its
/// target settles to whatever its kind, and a reading
/// taken under a shadow standing in neither the read set
/// nor the outside reads. An open or openat line
/// that returns a
/// descriptor for a path resolving to a directory on disk
/// records that directory for the number, a close line with a
/// recorded success forgets the number, and the duplicating
/// calls and the duplicating fcntl shapes copy an entry to the
/// number they create, never to a spelled target or floor the
/// kernel did not hand out. An fcntl line in the set flags
/// shape moves the flag of a recorded entry and creates
/// nothing. Each entry carries whether it holds the close on
/// exec flag, and a successful exec closes the flagged entries
/// of its process, in the shared map itself when the map is
/// held in common. Split lines are reassembled while the lines
/// are read, the plain calls and the exec family alike, and a
/// pair a thread began completes under the leader number its
/// trace names through the superseded banner or the pid
/// changed tail, the state under the leader number adopted
/// standing in common with the starting number from the
/// banner onward. A bracketed process id prefix is rewritten
/// to the bare spelling as each line enters the parse, so a
/// bracketed line is judged with the state of the process its
/// bracket names exactly as its bare spelling is judged.
pub fn parse_trace(text: &str, root: &Path) -> Result<TraceRead, BlindgateError> {
    parse_trace_with_fs(text, root, true, &OsFs)
}

/// The parse entry with its shape refusal switch standing open.
///
/// A capture the tool makes itself is produced by strace and is
/// judged with no shape check standing between the capture and
/// the read set, which is the switch position the Python parse
/// entry carries for its own captures.
pub fn parse_trace_with_switch(
    text: &str,
    root: &Path,
    check_shape: bool,
) -> Result<TraceRead, BlindgateError> {
    parse_trace_with_fs(text, root, check_shape, &OsFs)
}

/// Parse a trace text using an explicit [`TraceFs`] filesystem implementation.
pub fn parse_trace_with_fs(
    text: &str,
    root: &Path,
    check_shape: bool,
    fs: &dyn TraceFs,
) -> Result<TraceRead, BlindgateError> {
    let root_path = realpath_with_fs(&absolute_root(root), fs);
    if check_shape {
        refuse_unshaped_trace(text, "log")?;
    }
    let mut reads = BTreeSet::new();
    let mut outside = BTreeSet::new();
    let mut cwd_by_pid: HashMap<PidKey, CwdCell> = HashMap::new();
    let mut fds_by_pid: HashMap<PidKey, FdMap> = HashMap::new();
    let mut roots_by_pid: HashMap<PidKey, RootCell> = HashMap::new();
    let mut mounts_by_pid: HashMap<PidKey, MountCell> = HashMap::new();
    let mut pending: HashMap<(PidKey, String), String> = HashMap::new();
    let mut clone_halves: HashMap<(PidKey, String), (bool, bool)> = HashMap::new();
    let mut exec_halves: HashMap<(PidKey, String), PidKey> = HashMap::new();
    let mut exec_links: HashMap<PidKey, PidKey> = HashMap::new();
    for spelled_line in split_lines(text) {
        let raw_line = bare_pid_form(spelled_line);
        if let Some((name, prefix)) = kept_unfinished(&raw_line) {
            pending.insert((pid_key(&raw_line), name), prefix);
            continue;
        }
        if let Some(sharing) = kept_clone_half(&raw_line) {
            clone_halves.insert((pid_key(&raw_line), "clone".to_string()), sharing);
            continue;
        }
        if let Some(sharing) = kept_clone3_half(&raw_line) {
            clone_halves.insert((pid_key(&raw_line), "clone3".to_string()), sharing);
            continue;
        }
        if let Some((starter, survivor, call)) = kept_exec_half(&raw_line) {
            exec_halves.insert((starter.clone(), call.to_string()), survivor.clone());
            exec_links.insert(survivor, starter);
            continue;
        }
        let line = spend_resumed(&raw_line, &mut pending);
        let pid = pid_key(&line);
        if is_exit_line(&line) {
            let exec_kept = exec_halves.contains_key(&(pid.clone(), "execve".to_string()))
                || exec_halves.contains_key(&(pid.clone(), "execveat".to_string()));
            clear_process_links(
                pid.clone(),
                &mut pending,
                &mut clone_halves,
                &mut exec_halves,
                &mut exec_links,
            );
            if !exec_kept {
                cwd_by_pid.remove(&pid);
                fds_by_pid.remove(&pid);
                roots_by_pid.remove(&pid);
                mounts_by_pid.remove(&pid);
            }
            continue;
        }
        if let Some((survivor, starter)) = superseded_match(&line) {
            let survivor_key = Some(survivor);
            let starter_key = Some(starter);
            exec_links.insert(survivor_key.clone(), starter_key.clone());
            adopt_starter_state(
                &mut cwd_by_pid,
                &mut fds_by_pid,
                &mut roots_by_pid,
                &mut mounts_by_pid,
                survivor_key.clone(),
                starter_key,
                &root_path,
            );
            pending.retain(|(owner, _), _| *owner != survivor_key);
            clone_halves.remove(&(survivor_key.clone(), "clone".to_string()));
            clone_halves.remove(&(survivor_key.clone(), "clone3".to_string()));
            exec_halves.remove(&(survivor_key.clone(), "execve".to_string()));
            exec_halves.remove(&(survivor_key, "execveat".to_string()));
            continue;
        }
        if let Some(fork) = fork_match(&line) {
            if !fork.child.is_zero() {
                let child = Some(fork.child);
                let (share_files, share_fs) =
                    if fork.resumed && (fork.name == "clone" || fork.name == "clone3") {
                        clone_halves
                            .remove(&(pid.clone(), fork.name.clone()))
                            .unwrap_or((false, false))
                    } else if fork.resumed {
                        (false, false)
                    } else {
                        clone_halves.remove(&(pid.clone(), "clone".to_string()));
                        clone_halves.remove(&(pid.clone(), "clone3".to_string()));
                        fork_line_sharing(&line, &fork.name)
                    };
                let parent_cell = cwd_cell(&mut cwd_by_pid, pid.clone(), &root_path);
                if share_fs {
                    cwd_by_pid.insert(child.clone(), parent_cell.clone());
                } else {
                    let standing = parent_cell.borrow().clone();
                    cwd_by_pid.insert(child.clone(), Rc::new(RefCell::new(standing)));
                }
                let parent_root = root_cell(&mut roots_by_pid, pid.clone());
                if share_fs {
                    roots_by_pid.insert(child.clone(), parent_root.clone());
                } else {
                    let standing = parent_root.borrow().clone();
                    roots_by_pid.insert(child.clone(), Rc::new(RefCell::new(standing)));
                }
                let parent_grafts = mount_cell(&mut mounts_by_pid, pid.clone());
                if share_fs {
                    mounts_by_pid.insert(child.clone(), parent_grafts.clone());
                } else {
                    let standing = parent_grafts.borrow().clone();
                    mounts_by_pid.insert(child.clone(), Rc::new(RefCell::new(standing)));
                }
                let parent_fds = fds_map(&mut fds_by_pid, pid);
                if share_files {
                    fds_by_pid.insert(child.clone(), parent_fds.clone());
                } else {
                    let snapshot = parent_fds.borrow().clone();
                    fds_by_pid.insert(child.clone(), Rc::new(RefCell::new(snapshot)));
                }
                clear_process_links(
                    child,
                    &mut pending,
                    &mut clone_halves,
                    &mut exec_halves,
                    &mut exec_links,
                );
                continue;
            }
        }
        if let Some((name, end)) = resumed_marker(&line) {
            if EXEC_CALLS.contains(&name) {
                let starter = if exec_halves.contains_key(&(pid.clone(), name.to_string())) {
                    pid.clone()
                } else {
                    exec_links.get(&pid).cloned().flatten()
                };
                if let Some(starter_pid) = starter {
                    let starter_key = Some(starter_pid);
                    if exec_halves.contains_key(&(starter_key.clone(), name.to_string())) {
                        exec_halves.remove(&(starter_key.clone(), name.to_string()));
                        exec_links.remove(&pid);
                        if starter_key != pid {
                            adopt_starter_state(
                                &mut cwd_by_pid,
                                &mut fds_by_pid,
                                &mut roots_by_pid,
                                &mut mounts_by_pid,
                                pid.clone(),
                                starter_key,
                                &root_path,
                            );
                        }
                        let tail = &line[end..];
                        let region = match tail.rfind(')') {
                            Some(closing) => &tail[closing + 1..],
                            None => tail,
                        };
                        if let Some(value) = find_return(region) {
                            if !value.is_negative() {
                                if let Some(fds) = fds_by_pid.get(&pid) {
                                    close_flagged_entries(fds);
                                }
                            }
                        }
                    }
                }
                continue;
            }
        }
        if let Some(end) = whole_exec_end(&line, "execve") {
            if !line_is_unfinished(&line) {
                if let Some(value) = find_return(&line[end..]) {
                    if !value.is_negative() {
                        if let Some(fds) = fds_by_pid.get(&pid) {
                            close_flagged_entries(fds);
                        }
                    }
                }
                continue;
            }
        }
        if let Some(end) = whole_exec_end(&line, "execveat") {
            if !line_is_unfinished(&line) {
                if let Some(value) = find_return(&line[end..]) {
                    if !value.is_negative() {
                        if let Some(fds) = fds_by_pid.get(&pid) {
                            close_flagged_entries(fds);
                        }
                    }
                }
                continue;
            }
        }
        if let Some((raw, end)) = match_chdir(&line) {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    let target = slash_fold(&unescape(raw));
                    if !target.is_empty() {
                        let cell = cwd_cell(&mut cwd_by_pid, pid.clone(), &root_path);
                        let standing = cell.borrow().clone();
                        let mounting = mount_standing(&mounts_by_pid, &pid);
                        let root_base = root_standing(&roots_by_pid, &pid);
                        let settled = match &root_base {
                            Some(root_base) if domain_absolute(&target) => {
                                modelled_landing(
                                    &target,
                                    root_base,
                                    ROOT_RULES,
                                    fs,
                                    &Walk::plain(&mounting),
                                )
                                .1
                            }
                            Some(root_base) if is_within(&standing, root_base) => {
                                settle_relative_under_root(
                                    &standing,
                                    root_base,
                                    &target,
                                    fs,
                                    &Walk::plain(&mounting),
                                )
                                .1
                            }
                            _ if !mounting.is_empty() && !domain_absolute(&target) => {
                                settle_spelling_through_grafts(
                                    &standing,
                                    &target,
                                    &Walk::plain(&mounting),
                                    root_base.as_deref(),
                                    fs,
                                )
                            }
                            _ => {
                                let candidate = if domain_absolute(&target) {
                                    target.clone()
                                } else {
                                    posix_join(&standing, &target)
                                };
                                realpath_with_fs(&candidate, fs)
                            }
                        };
                        *cell.borrow_mut() = settled;
                    }
                }
            }
            continue;
        }
        if let Some((raw, end)) = match_chroot(&line) {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    let cwd = cwd_cell(&mut cwd_by_pid, pid.clone(), &root_path)
                        .borrow()
                        .clone();
                    let mounting = mount_standing(&mounts_by_pid, &pid);
                    set_root_state(&mut roots_by_pid, pid, &unescape(raw), &cwd, &mounting, fs);
                }
            }
            continue;
        }
        if let Some((raw, second, end)) = match_pivot_root(&line) {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    let cwd = cwd_cell(&mut cwd_by_pid, pid.clone(), &root_path)
                        .borrow()
                        .clone();
                    let standing_root = root_standing(&roots_by_pid, &pid);
                    let old_root = standing_root.clone().unwrap_or_else(|| root_path.clone());
                    let mounting = mount_standing(&mounts_by_pid, &pid);
                    let name = unescape(raw);
                    // The second argument settles as a spelling
                    // in the state standing before the call, and
                    // the first argument's own landing names the
                    // tree a graft the call spends stands in,
                    // both read before the root state moves
                    // (S44-2 and S44-5).
                    let put_old_settled = settle_root_name_full(
                        &unescape(second),
                        &cwd,
                        standing_root.as_deref(),
                        &mounting,
                        false,
                        fs,
                    );
                    let first_settled = settle_root_name_full(
                        &name,
                        &cwd,
                        standing_root.as_deref(),
                        &mounting,
                        true,
                        fs,
                    );
                    // The judging world of the graft this
                    // call sets, settled in the spend below
                    // from the put old settlement's world.
                    let mut graft_via: Option<u64> = None;
                    if let Some((first_landing, _, _)) = &first_settled {
                        // The spend of S44-5 takes every
                        // standing naming the tree the call
                        // roots, standing wherever it stands
                        // in its stack under S45-7, and the
                        // copies of any binding it takes fall
                        // with it. The standings the call
                        // re-roots are carried again in the
                        // same pass, a standing at a point in
                        // the tree the call roots standing in
                        // that tree from the call, and one
                        // standing in the tree the call
                        // replaces standing in the replaced
                        // tree, which the graft the call sets
                        // carries from the call.
                        let cell = mount_cell(&mut mounts_by_pid, pid.clone());
                        let mut standing = cell.borrow_mut();
                        let spent: Vec<u64> = standing
                            .standings
                            .iter()
                            .filter(|entry| entry.tree == *first_landing)
                            .map(|entry| entry.id)
                            .collect();
                        // The graft takes its judging world
                        // from the put old settlement, the
                        // world that settlement ended in,
                        // except where that world is the
                        // inside world of a standing this
                        // call spends. The spent standing is
                        // a standing whose tree the call
                        // roots, and the world it opened
                        // does not survive the call, the
                        // rooted process settling in the
                        // world the spent standing itself
                        // judged in, so the graft takes
                        // that world instead and judges in
                        // the world the rooted process
                        // settles in, as a graft arising
                        // through a graft already does.
                        if let Some((_, _, put_via)) = &put_old_settled {
                            graft_via = *put_via;
                            if let Some(via) = put_via {
                                if let Some(entry) = standing.standings.iter().find(|entry| {
                                    entry.tree == *first_landing && entry.inside_via == Some(*via)
                                }) {
                                    graft_via = entry.judge_via;
                                }
                            }
                        }
                        standing
                            .standings
                            .retain(|entry| entry.tree != *first_landing);
                        drop_copies(&mut standing, &spent);
                        let marker = standing_root.as_deref().unwrap_or("/");
                        for entry in standing.standings.iter_mut() {
                            if entry.carry == marker {
                                entry.carry = if is_within(&entry.point, first_landing) {
                                    first_landing.clone()
                                } else {
                                    old_root.clone()
                                };
                            }
                        }
                    }
                    set_root_state(&mut roots_by_pid, pid.clone(), &name, &cwd, &mounting, fs);
                    if let (Some((point, _, _)), Some((first_landing, _, _))) =
                        (&put_old_settled, &first_settled)
                    {
                        if point != first_landing && is_within(point, first_landing) {
                            let cell = mount_cell(&mut mounts_by_pid, pid.clone());
                            let mut standing = cell.borrow_mut();
                            let id = standing.fresh_id();
                            standing.standings.push(Standing {
                                point: point.clone(),
                                tree: old_root.clone(),
                                carry: first_landing.clone(),
                                kind: StandingKind::Cross,
                                file: false,
                                judge_via: graft_via,
                                inside_via: graft_via,
                                id,
                            });
                        }
                    }
                    if cwd == old_root {
                        if let Some(new_root) = root_standing(&roots_by_pid, &pid) {
                            let cell = cwd_cell(&mut cwd_by_pid, pid.clone(), &root_path);
                            *cell.borrow_mut() = new_root;
                        }
                    }
                }
            }
            continue;
        }
        if let Some((raw, end)) = match_umount2(&line) {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    let cwd = cwd_cell(&mut cwd_by_pid, pid.clone(), &root_path)
                        .borrow()
                        .clone();
                    let standing_root = root_standing(&roots_by_pid, &pid);
                    let mounting = mount_standing(&mounts_by_pid, &pid);
                    // The target settles through the
                    // standings standing with its last step
                    // coming to rest at the point it names
                    // rather than in the tree the point
                    // carries, and the top standing at the
                    // point the settlement names drops,
                    // whatever its kind under S45-7, the
                    // standing the settlement's own context
                    // and world name standing first in the
                    // drop's reading and the newest standing
                    // at the point standing behind it, its
                    // tree standing on as a detached floor
                    // for the bases the drop leaves inside
                    // it (S44-6).
                    if let Some((point, settle_ctx, settle_via)) = settle_root_name_full(
                        &unescape(raw),
                        &cwd,
                        standing_root.as_deref(),
                        &mounting,
                        false,
                        fs,
                    ) {
                        let cell = mount_cell(&mut mounts_by_pid, pid);
                        let mut standing = cell.borrow_mut();
                        let at = standing
                            .standings
                            .iter()
                            .rposition(|entry| {
                                entry.point == point
                                    && entry.carry == settle_ctx
                                    && entry.judge_via == settle_via
                            })
                            .or_else(|| {
                                standing
                                    .standings
                                    .iter()
                                    .rposition(|entry| entry.point == point)
                            });
                        if let Some(at) = at {
                            let entry = standing.standings.remove(at);
                            if !standing.detached.contains(&entry.tree) {
                                standing.detached.push(entry.tree.clone());
                            }
                            drop_copies(&mut standing, &[entry.id]);
                        }
                    }
                }
            }
            continue;
        }
        if let Some((source, target, fstype, flags, end)) = match_mount(&line) {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    judge_mount_line(
                        source,
                        target,
                        fstype,
                        &flags,
                        pid.clone(),
                        &mut cwd_by_pid,
                        &mut roots_by_pid,
                        &mut mounts_by_pid,
                        &root_path,
                        fs,
                    );
                }
            }
            continue;
        }
        if let Some((number, end)) = match_number_call(&line, "fchdir") {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    let entry = fds_by_pid
                        .get(&pid)
                        .and_then(|fds| fds.borrow().get(&number).cloned());
                    if let Some(entry) = entry {
                        let cell = cwd_cell(&mut cwd_by_pid, pid, &root_path);
                        *cell.borrow_mut() = entry.resolved;
                    }
                }
            }
            continue;
        }
        if let Some((number, end)) = match_number_call(&line, "close") {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    if let Some(fds) = fds_by_pid.get(&pid) {
                        fds.borrow_mut().remove(&number);
                    }
                }
            }
            continue;
        }
        if let Some((first, last, flags, end)) = match_close_range(&line) {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    if let Some(fds) = fds_by_pid.get(&pid) {
                        if flags.split('|').any(|token| token == "CLOSE_RANGE_CLOEXEC") {
                            flag_range(fds, &first, &last);
                        } else {
                            forget_range(fds, &first, &last);
                        }
                    }
                }
            }
            continue;
        }
        if let Some((source, end)) = match_number_call(&line, "dup") {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    let fds = fds_map(&mut fds_by_pid, pid);
                    copy_descriptor(&fds, source, value, false);
                }
            }
            continue;
        }
        let dup_pair = match_dup2(&line)
            .map(|(source, target, end)| (source, target, end, false))
            .or_else(|| match_dup3(&line).map(|(source, target, end)| (source, target, end, true)));
        if let Some((source, target, end, is_dup3)) = dup_pair {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    let cloexec = is_dup3 && carries_cloexec(argument_flags_text(&line, end));
                    let fds = fds_map(&mut fds_by_pid, pid);
                    copy_descriptor(&fds, source, target, cloexec);
                }
            }
            continue;
        }
        if let Some((fd, args, end)) = match_fcntl(&line) {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    match args {
                        FcntlArgs::SetFd(flags_text) => {
                            if let Some(fds) = fds_by_pid.get(&pid) {
                                reflag_descriptor(fds, fd, &flags_text);
                            }
                        }
                        FcntlArgs::DupFd { cloexec } => {
                            let fds = fds_map(&mut fds_by_pid, pid);
                            copy_descriptor(&fds, fd, value, cloexec);
                        }
                    }
                }
            }
            continue;
        }
        if let Some((raw, end)) = match_open(&line) {
            if let Some(value) = find_return(&line[end..]) {
                if !value.is_negative() {
                    let fds = fds_map(&mut fds_by_pid, pid.clone());
                    let base = cwd_cell(&mut cwd_by_pid, pid.clone(), &root_path)
                        .borrow()
                        .clone();
                    let cloexec = carries_cloexec(argument_flags_text(&line, end));
                    let raw_text = unescape(raw);
                    let standing = root_standing(&roots_by_pid, &pid);
                    let mounting = mount_standing(&mounts_by_pid, &pid);
                    let rebased = match &standing {
                        Some(root_base) if slash_fold(&raw_text).starts_with('/') => {
                            modelled_landing(
                                &slash_fold(&raw_text),
                                root_base,
                                ROOT_RULES,
                                fs,
                                &Walk::plain(&mounting),
                            )
                            .1
                        }
                        _ => raw_text.clone(),
                    };
                    record_opened_descriptor(
                        &fds,
                        &rebased,
                        &base,
                        &root_path,
                        value,
                        cloexec,
                        standing.as_deref(),
                        &mounting,
                        fs,
                    );
                }
            }
            continue;
        }
        if let Some(matched) = find_openat(&line).or_else(|| find_openat2(&line)) {
            judge_open_call(
                &matched,
                &line,
                pid,
                &mut fds_by_pid,
                &mut cwd_by_pid,
                &mut roots_by_pid,
                &mut mounts_by_pid,
                &root_path,
                &mut reads,
                &mut outside,
                fs,
            );
        }
    }
    Ok(TraceRead {
        reads: reads.into_iter().collect(),
        outside_reads: outside.into_iter().collect(),
    })
}

/// Judge one open family call the matcher has read, openat
/// or openat2 standing in one match under S17-1, so the two
/// calls share this one judgement and no twin of it stands.
/// An absolute spelling read while a root state stands for
/// its process and no resolve rule governs the call is
/// judged by its settlement under that root instead, under
/// S43-3, its descriptor recorded from the same settlement.
/// A relative spelling standing under no rule, taken from
/// a base standing under the root, settles under the
/// root's clamp, the standing S43-3 states, so a spelling
/// crossing the root settles at the root rather than at
/// the host parent, and a directory the call records
/// settles under the same clamp.
/// The descriptor the call names resolves against its entry
/// or against the directory in force, a successful return
/// records a descriptor where the target stands as a
/// directory, and a read the flags earn enters the read set
/// or the outside set under the scoped canonical reading.
/// An openat2 whose resolve value carries a rule the slice
/// 32 reading governs is judged by the settlement that rule
/// states instead, under S32-3 to S32-6, its descriptor
/// recorded from the same settlement, while an absolute
/// spelling under RESOLVE_BENEATH alone and any spelling
/// the slash domain does not settle stand under the standing
/// reading as those obligations state. Every settlement
/// the judgement makes consults the graft standing of the
/// process under S44-3, the modelled landing and the
/// clamped settlement in the shared walk itself and a
/// spelling taken from a base a graft carries in a
/// settlement through the grafts before the standing
/// scoping judges it.
#[allow(clippy::too_many_arguments)]
fn judge_open_call(
    matched: &OpenatMatch<'_>,
    line: &str,
    pid: PidKey,
    fds_by_pid: &mut HashMap<PidKey, FdMap>,
    cwd_by_pid: &mut HashMap<PidKey, CwdCell>,
    roots_by_pid: &mut HashMap<PidKey, RootCell>,
    mounts_by_pid: &mut HashMap<PidKey, MountCell>,
    root_path: &str,
    reads: &mut BTreeSet<String>,
    outside: &mut BTreeSet<String>,
    fs: &dyn TraceFs,
) {
    let dirfd_token = matched.dirfd.trim_matches(is_ws);
    let raw_path = slash_fold(&unescape(matched.raw_path));
    let standing_root = root_standing(roots_by_pid, &pid);
    let mounting = mount_standing(mounts_by_pid, &pid);
    let walk = Walk::plain(&mounting);
    let fds = fds_map(fds_by_pid, pid.clone());
    let mut entry: Option<FdEntry> = None;
    let base = if dirfd_token == "AT_FDCWD" {
        cwd_cell(cwd_by_pid, pid, root_path).borrow().clone()
    } else if is_digit_token(dirfd_token) && fds.borrow().contains_key(&parse_number(dirfd_token)) {
        let found = fds
            .borrow()
            .get(&parse_number(dirfd_token))
            .cloned()
            .expect("the entry stands under the number just checked");
        let resolved = found.resolved.clone();
        entry = Some(found);
        resolved
    } else {
        cwd_cell(cwd_by_pid, pid, root_path).borrow().clone()
    };
    let rules = resolve_rules(matched.resolve);
    let absolute = domain_absolute(&raw_path);
    let modelled = rules.governs()
        && !(absolute && !raw_path.starts_with('/'))
        && !(rules.beneath && !rules.in_root && absolute);
    let (landing, landing_base, landing_rules) = if modelled {
        if absolute && raw_path.starts_with('/') && !rules.in_root {
            match &standing_root {
                Some(root_base) => {
                    let composed = ResolveRules {
                        beneath: rules.beneath,
                        in_root: true,
                        no_symlinks: rules.no_symlinks,
                    };
                    (
                        Some(modelled_landing(&raw_path, root_base, composed, fs, &walk)),
                        root_base.clone(),
                        composed,
                    )
                }
                None => (
                    Some(modelled_landing(&raw_path, &base, rules, fs, &walk)),
                    base.clone(),
                    rules,
                ),
            }
        } else {
            (
                Some(modelled_landing(&raw_path, &base, rules, fs, &walk)),
                base.clone(),
                rules,
            )
        }
    } else if absolute && raw_path.starts_with('/') {
        match &standing_root {
            Some(root_base) => (
                Some(modelled_landing(
                    &raw_path, root_base, ROOT_RULES, fs, &walk,
                )),
                root_base.clone(),
                ROOT_RULES,
            ),
            None => (None, base.clone(), rules),
        }
    } else {
        (None, base.clone(), rules)
    };
    let returned = find_return(&line[matched.end..]);
    if let Some(value) = &returned {
        if !value.is_negative() {
            let cloexec = carries_cloexec(matched.flags);
            match &landing {
                Some((spelled, resolved)) if !raw_path.is_empty() => {
                    record_modelled_descriptor(
                        &fds,
                        spelled,
                        resolved,
                        root_path,
                        value.clone(),
                        cloexec,
                        &mounting,
                        fs,
                    );
                }
                _ => {
                    record_opened_descriptor(
                        &fds,
                        &raw_path,
                        &base,
                        root_path,
                        value.clone(),
                        cloexec,
                        standing_root.as_deref(),
                        &mounting,
                        fs,
                    );
                }
            }
        }
    }
    if !is_read(matched.flags) {
        return;
    }
    let Some(value) = returned else {
        return;
    };
    if value.is_negative() {
        return;
    }
    let (relative, outside_path) = match &landing {
        Some((spelled, resolved)) => modelled_scoped(
            spelled,
            resolved,
            root_path,
            &landing_base,
            landing_rules,
            fs,
            &walk,
        ),
        None => match &standing_root {
            Some(root_base) if !domain_absolute(&raw_path) && is_within(&base, root_base) => {
                clamped_scoped(&raw_path, &base, root_base, root_path, fs, &walk)
            }
            _ if !mounting.is_empty()
                && (!domain_absolute(&raw_path) || raw_path.starts_with('/')) =>
            {
                // A spelling taken from a base a standing
                // carries settles through the standings
                // first, the settled host spelling then
                // standing judged by the standing scoping
                // exactly as a settled spelling is judged
                // (S44-3).
                let settled = settle_spelling_through_grafts(
                    &base,
                    &raw_path,
                    &walk,
                    standing_root.as_deref(),
                    fs,
                );
                canonical_scoped_based_with_fs(&settled, root_path, Some(&base), fs)
            }
            _ => canonical_scoped_based_with_fs(&raw_path, root_path, Some(&base), fs),
        },
    };
    // A reading taken under a shadow stands in neither
    // the read set nor the outside reads under S45-4,
    // whatever the arm that settled the spelling judged
    // of its landing, so the landing each arm settled
    // on stands checked against the shadows standing
    // and a landing under one clears both judgements.
    let landed = match &landing {
        Some((_, resolved)) => Some(resolved.clone()),
        None => match &standing_root {
            Some(root_base) if !domain_absolute(&raw_path) && is_within(&base, root_base) => {
                Some(settle_relative_under_root(&base, root_base, &raw_path, fs, &walk).1)
            }
            _ if !mounting.is_empty()
                && (!domain_absolute(&raw_path) || raw_path.starts_with('/')) =>
            {
                Some(settle_spelling_through_grafts(
                    &base,
                    &raw_path,
                    &walk,
                    standing_root.as_deref(),
                    fs,
                ))
            }
            _ => None,
        },
    };
    let (relative, outside_path) = match landed {
        Some(path) if mounting.stands_under_shadow(&path) => (None, None),
        _ => (relative, outside_path),
    };
    if let Some(relative) = relative {
        reads.insert(relative);
    } else if let Some(outside_path) = outside_path {
        outside.insert(outside_path);
    } else if let Some(entry) = &entry {
        let through_inside_entry =
            entry.inside && !raw_path.is_empty() && !domain_absolute(&raw_path);
        if through_inside_entry {
            let resolved = match &landing {
                Some((_, resolved)) => resolved.clone(),
                None => match &standing_root {
                    Some(root_base)
                        if !domain_absolute(&raw_path) && is_within(&base, root_base) =>
                    {
                        settle_relative_under_root(&base, root_base, &raw_path, fs, &walk).1
                    }
                    _ if !mounting.is_empty() => settle_spelling_through_grafts(
                        &base,
                        &raw_path,
                        &walk,
                        standing_root.as_deref(),
                        fs,
                    ),
                    _ => realpath_with_fs(&posix_join(&base, &raw_path), fs),
                },
            };
            let base_landing = match &landing {
                Some(_) if rules.no_symlinks => normpath(&base),
                _ => realpath_with_fs(&base, fs),
            };
            if resolved != root_path
                && resolved != base_landing
                && relative_to(&resolved, root_path).is_none()
                && !mounting.stands_under_shadow(&resolved)
            {
                outside.insert(resolved);
            }
        }
    }
}

/// Return the sorted read set found in an strace log text.
///
/// The read set is one half of the pair form, kept under its
/// slice 1 name.
pub fn parse_strace_log(text: &str, root: &Path) -> Result<Vec<String>, BlindgateError> {
    Ok(parse_trace(text, root)?.reads)
}

/// Return the sorted read set found in an strace log text using an explicit [`TraceFs`].
pub fn parse_strace_log_with_fs(
    text: &str,
    root: &Path,
    fs: &dyn TraceFs,
) -> Result<Vec<String>, BlindgateError> {
    Ok(parse_trace_with_fs(text, root, true, fs)?.reads)
}

fn is_digit_token(token: &str) -> bool {
    !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescape_reads_the_strace_spellings() {
        assert_eq!(unescape("plain"), "plain");
        assert_eq!(unescape("a\\nb"), "a\nb");
        assert_eq!(unescape("a\\tb"), "a\tb");
        assert_eq!(unescape("a\\\"b"), "a\"b");
        assert_eq!(unescape("a\\\\b"), "a\\b");
        assert_eq!(unescape("a\\rb"), "arb");
        assert_eq!(unescape("a\\"), "a\\");
    }

    #[test]
    fn read_flags_follow_the_content_rule() {
        assert!(is_read("O_RDONLY"));
        assert!(is_read("O_RDWR|O_CLOEXEC"));
        assert!(!is_read("O_WRONLY|O_CREAT|O_TRUNC"));
        assert!(!is_read("O_PATH"));
        assert!(!is_read("O_DIRECTORY|O_RDONLY"));
        assert!(!is_read("O_CREAT"));
    }

    #[test]
    fn returns_read_whole_tokens_in_decimal_and_hex() {
        assert_eq!(find_return(") = 3"), Some(Num::from(3)));
        assert_eq!(
            find_return(") = -1 ENOENT (No such file or directory)"),
            Some(Num::from(-1))
        );
        assert_eq!(find_return(") = 0x3"), Some(Num::from(3)));
        assert_eq!(
            find_return(") = -0x1 ENOENT (No such file or directory)"),
            Some(Num::from(-1))
        );
        assert_eq!(find_return(" <unfinished ...>"), None);
        assert_eq!(find_return(""), None);
        assert_eq!(find_return(") = ?"), None);
    }

    #[test]
    fn leading_zero_returns_read_as_the_decimal_they_spell() {
        assert_eq!(find_return(") = 010"), Some(Num::from(10)));
        assert_eq!(find_return(") = 00"), Some(Num::from(0)));
    }

    #[test]
    fn numbers_past_the_machine_word_stay_distinct_and_exact() {
        let word = Num::from_decimal(false, "9223372036854775807");
        let past = Num::from_decimal(false, "9223372036854775808");
        assert_ne!(past, word);
        assert!(past > word);
        assert_eq!(find_return(") = 9223372036854775808"), Some(past.clone()));
        assert_eq!(parse_number("9223372036854775808"), past);
        assert_ne!(
            parse_number("9223372036854775808"),
            parse_number("9223372036854775807")
        );
        assert_eq!(parse_number("09223372036854775808"), past);
        assert_eq!(
            find_return(") = 0x10000000000000000"),
            Some(Num::from_decimal(false, "18446744073709551616"))
        );
        assert_eq!(
            find_return(") = -9223372036854775809"),
            Some(Num::from_decimal(true, "9223372036854775809"))
        );
        assert!(Num::from_decimal(true, "9223372036854775809") < Num::from(i64::MIN));
        assert_eq!(find_return(") = -0"), Some(Num::from(0)));
    }

    #[test]
    fn whitespace_only_descriptor_segment_still_reads() {
        let blank = find_openat("4321 openat( , \"src/app.py\", O_RDONLY) = 3")
            .expect("a blank segment holds the shape");
        assert_eq!(blank.raw_path, "src/app.py");
        let tabbed = find_openat("4321 openat(\t, \"src/app.py\", O_RDONLY) = 3")
            .expect("a tab segment holds the shape");
        assert_eq!(tabbed.raw_path, "src/app.py");
        assert!(find_openat("4321 openat(, \"src/app.py\", O_RDONLY) = 3").is_none());
    }

    #[test]
    fn unit_separator_before_a_return_still_reads() {
        assert_eq!(find_return(") =\u{001F}3"), Some(Num::from(3)));
    }

    #[test]
    fn openat_shape_needs_its_whole_call() {
        let line = "4321 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = 3";
        let matched = find_openat(line).expect("a whole call reads");
        assert_eq!(matched.raw_path, "src/app.py");
        assert_eq!(matched.flags, "O_RDONLY");
        assert!(find_openat("4321 openat(AT_FDCWD, src/app.py, O_RDONLY) = 3").is_none());
        assert!(find_openat("4321 openat(AT_FDCWD, \"src/app.py\") = 3").is_none());
        assert!(find_openat("4321 read(3, \"payload\", 7) = 7").is_none());
    }

    #[test]
    fn pid_changed_tail_names_the_completion_number() {
        assert_eq!(
            pid_changed_tail(
                "4321 execve(\"/bin/x\", [\"x\"], 0x55 /* 12 vars */ <pid changed to 4322 ...>"
            ),
            Some(Num::from(4322))
        );
        assert_eq!(pid_changed_tail("4321 execve(\"/bin/x\") = 0"), None);
        assert_eq!(
            pid_changed_tail("4321 execve(\"/bin/x\" <pid changed to 4322 ...> trailing"),
            None
        );
    }

    #[test]
    fn argument_flags_text_reads_the_trailing_segment() {
        let line = "4321 dup3(3, 4, O_CLOEXEC) = 4";
        let (_, _, end) = match_dup3(line).expect("the dup3 shape reads");
        assert_eq!(argument_flags_text(line, end), "O_CLOEXEC");
        let line = "4321 open(\"docs\", O_RDONLY|O_CLOEXEC) = 3";
        let (_, end) = match_open(line).expect("the open shape reads");
        assert_eq!(argument_flags_text(line, end), "O_RDONLY|O_CLOEXEC");
        let line = "4321 dup3(3, 4) = 4";
        let (_, _, end) = match_dup3(line).expect("the flagless dup3 shape reads");
        assert_eq!(argument_flags_text(line, end), "4");
    }

    #[test]
    fn fcntl_shapes_read_by_command() {
        let line = "4321 fcntl(3, F_SETFD, FD_CLOEXEC) = 0";
        let (fd, args, _) = match_fcntl(line).expect("the set flags shape reads");
        assert_eq!(fd, Num::from(3));
        assert!(matches!(args, FcntlArgs::SetFd(ref text) if text == "FD_CLOEXEC"));
        let line = "4321 fcntl(3, F_DUPFD_CLOEXEC, 0) = 4";
        let (_, args, _) = match_fcntl(line).expect("the cloexec dup shape reads");
        assert!(matches!(args, FcntlArgs::DupFd { cloexec: true }));
        let line = "4321 fcntl(3, F_DUPFD, 2) = 5";
        let (_, args, _) = match_fcntl(line).expect("the dup shape reads");
        assert!(matches!(args, FcntlArgs::DupFd { cloexec: false }));
        assert!(match_fcntl("4321 fcntl(3, F_GETFD) = 0").is_none());
        assert!(match_fcntl("4321 fcntl(3, F_DUPFD, FD_CLOEXEC) = 4").is_none());
    }

    #[test]
    fn kept_halves_follow_the_shape_rules() {
        let kept = kept_unfinished("4321 chdir(\"docs\" <unfinished ...>")
            .expect("a whole argument half is kept");
        assert_eq!(kept.0, "chdir");
        assert_eq!(kept.1, "4321 chdir(\"docs\" ");
        assert!(kept_unfinished("4321 chdir(\"do <unfinished ...>").is_none());
        assert!(kept_unfinished("4321 read(3, \"x\" <unfinished ...>").is_none());
        let kept = kept_unfinished("4321 fcntl(3, F_DUPFD, 0 <unfinished ...>")
            .expect("an fcntl half is kept");
        assert_eq!(kept.0, "fcntl");
    }

    #[test]
    fn clone3_sharing_reads_only_the_struct_flags_at_the_top_level() {
        let line = "4321 clone3({flags=CLONE_FILES|CLONE_FS, exit_signal=SIGCHLD} => {parent_tid=[4322]}, 88) = 4322";
        assert_eq!(clone3_line_sharing(line), (true, true));
        let line =
            "4321 clone3({flags=0, stack={flags=CLONE_FILES}} => {parent_tid=[4322]}, 88) = 4322";
        assert_eq!(clone3_line_sharing(line), (false, false));
        let line = "4321 clone3(0x7f00 => {flags=CLONE_FILES}, 88) = 4322";
        assert_eq!(clone3_line_sharing(line), (false, false));
    }

    #[test]
    fn superseded_banner_reads_both_numbers() {
        assert_eq!(
            superseded_match("4322 +++ superseded by execve in pid 4321 +++"),
            Some((Num::from(4322), Num::from(4321)))
        );
        assert_eq!(
            superseded_match("+++ superseded by execve in pid 4321 +++"),
            None
        );
    }
}
