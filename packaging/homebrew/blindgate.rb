class Blindgate < Formula
  desc "Trace what a CI gate actually opened at the syscall level and diff it against its claimed surface"
  homepage "https://david-engelmann.github.io/blindgate/"
  version "0.23.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/blindgate/releases/download/v0.23.0/blindgate-v0.23.0-aarch64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end

    on_intel do
      url "https://github.com/david-engelmann/blindgate/releases/download/v0.23.0/blindgate-v0.23.0-x86_64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/blindgate/releases/download/v0.23.0/blindgate-v0.23.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end

    on_intel do
      url "https://github.com/david-engelmann/blindgate/releases/download/v0.23.0/blindgate-v0.23.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  def install
    bin.install "blindgate"
  end

  test do
    assert_match "blindgate #{version}", shell_output("#{bin}/blindgate --version")
  end
end
