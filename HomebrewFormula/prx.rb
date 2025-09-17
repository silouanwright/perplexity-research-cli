class Prx < Formula
  desc "Lightning-fast way to open Perplexity AI Research mode from terminal"
  homepage "https://github.com/silouanwright/perplexity-research-cli"
  url "https://github.com/silouanwright/perplexity-research-cli/releases/download/v#{version}/prx-macos.tar.gz"
  sha256 "PLACEHOLDER_SHA256"
  license "MIT"
  version "0.1.0"

  depends_on :macos

  def install
    bin.install "prx"
  end

  def caveats
    <<~EOS
      Chrome Extension Setup (for auto Research mode):

      1. Run: prx --install-extension
      2. Open Chrome/Edge and go to chrome://extensions/ or edge://extensions/
      3. Enable Developer Mode
      4. Click "Load unpacked"
      5. Select: ~/.config/prx/chrome-extension

      Basic usage:
        prx "your research query"

      Configuration:
        prx --init-config   Create config file at ~/.config/prx/config.toml

      Options:
        --browser chrome    Use Chrome instead of Edge
        --no-refocus        Don't return focus to original app
        --install-extension Install Chrome extension
        --version           Show version information

      Tip: Use natural language questions, not keywords!
      Good: prx "how do I implement OAuth2 in FastAPI?"
      Bad:  prx "oauth2 fastapi"
    EOS
  end

  test do
    assert_match "prx v", shell_output("#{bin}/prx --version")
  end
end