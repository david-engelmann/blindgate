class Blindgate < Formula
  desc "Trace what a CI gate actually opened at the syscall level and diff it against its claimed surface"
  homepage "https://david-engelmann.github.io/blindgate/"
  version "0.23.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/blindgate/releases/download/v0.23.0/blindgate-v0.23.0-aarch64-apple-darwin.tar.gz"
      sha256 "bf9317b7d0d7d22f4a75b86b7b2f7315c8843e8cc1f99fdcbe2674a3feec182c"
    end

    on_intel do
      url "https://github.com/david-engelmann/blindgate/releases/download/v0.23.0/blindgate-v0.23.0-x86_64-apple-darwin.tar.gz"
      sha256 "d1afef981565e87f8bc8e24aac0d984407b7f5fe19f58e62f9ff16247e6d89b1"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/blindgate/releases/download/v0.23.0/blindgate-v0.23.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "f2985e078688a3077601b1dab649050f511df5ba5c75fd7441e259a605ec1a32"
    end

    on_intel do
      url "https://github.com/david-engelmann/blindgate/releases/download/v0.23.0/blindgate-v0.23.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "85532da59ec2bf7a7e0ef6bb67091de8b6cc661dcc6436031310735711cc2ea4"
    end
  end

  def install
    bin.install "blindgate"
  end

  test do
    assert_match "blindgate #{version}", shell_output("#{bin}/blindgate --version")
  end
end
