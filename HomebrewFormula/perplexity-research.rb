class PerplexityResearch < Formula
  desc "Open Perplexity AI in Research mode from terminal"
  homepage "https://github.com/silouanwright/perplexity-research-cli"
  url "https://github.com/silouanwright/perplexity-research-cli/releases/download/v#{version}/perplexity-research-macos.tar.gz"
  sha256 "PLACEHOLDER_SHA256"
  license "MIT"
  version "0.1.0"

  depends_on :macos

  def install
    bin.install "perplexity-research"
  end

  def caveats
    <<~EOS
      Chrome Extension Setup (for auto Research mode):

      1. Run: perplexity-research --install-extension
      2. Open Chrome/Edge and go to chrome://extensions/ or edge://extensions/
      3. Enable Developer Mode
      4. Click "Load unpacked"
      5. Select: ~/.perplexity-research/chrome-extension

      Basic usage:
        perplexity-research "your research query"

      Options:
        --browser chrome    Use Chrome instead of Edge
        --no-refocus        Don't return focus to original app
        --install-extension Install Chrome extension
        --version           Show version information
    EOS
  end

  test do
    assert_match "perplexity-research v", shell_output("#{bin}/perplexity-research --version")
  end
end