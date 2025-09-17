# Deployment TODO

## Immediate Setup Tasks

### GitHub Repository
- [ ] Create GitHub repo at `github.com/[yourusername]/perplexity-research-cli`
- [ ] Update all placeholder URLs in:
  - `Cargo.toml:8` - repository URL
  - `HomebrewFormula/perplexity-research.rb:3,4` - homepage and download URL
  - `README.md` - all installation URLs
- [ ] Set up GitHub secrets:
  - `CARGO_REGISTRY_TOKEN` for crates.io publishing (optional)

### Initial Commit Decisions
- [ ] Remove `Cargo.lock` from `.gitignore` (recommended for binaries)
- [ ] Commit and push `Cargo.lock` for reproducible builds

## First Release Tasks

### Version Tagging
- [ ] Create and push tag `v0.1.0` to trigger release workflow
- [ ] GitHub Actions will build and create release with macOS binary

### Homebrew Distribution
- [ ] Create tap repository: `github.com/[yourusername]/homebrew-perplexity`
- [ ] Update SHA256 in formula after first release
- [ ] Test installation: `brew tap [yourusername]/perplexity && brew install perplexity-research`

## Chrome Extension Distribution

### Option 1: Chrome Web Store (Recommended for auto-updates)
- [ ] Create developer account ($5 one-time fee)
- [ ] Prepare store listing:
  - Privacy policy (required)
  - Screenshots (1280x800 or 640x400)
  - Promotional images
  - Detailed description
- [ ] Submit for review (takes 1-3 days typically)
- [ ] Can publish as "unlisted" for private distribution with auto-updates

### Option 2: Self-hosting
- [ ] Current `--install-extension` works but no auto-updates
- [ ] Consider hosting updates.xml for self-managed updates
- [ ] Document manual update process for users

## Testing Checklist

### Pre-release Testing
- [ ] Test `--install-extension` flag functionality
- [ ] Test with Chrome (not just Edge)
- [ ] Test with Safari support
- [ ] Test on clean macOS system
- [ ] Verify accessibility permissions flow

### Error Handling Verification
- [ ] Test when browser is not installed
- [ ] Test when accessibility permissions denied
- [ ] Test with no internet connection
- [ ] Test with Perplexity site changes

## Future Enhancements to Consider

### Cross-platform Support
- [ ] Linux support (would need X11/Wayland window management)
- [ ] Windows support (would need different automation approach)

### Feature Additions
- [ ] Config file support (`~/.perplexity-research/config.toml`)
- [ ] Multiple search engine support (ChatGPT, Claude, etc.)
- [ ] Search history tracking
- [ ] Custom browser profiles

### Distribution Improvements
- [ ] Publish to crates.io for `cargo install perplexity-research`
- [ ] Consider creating a macOS .app bundle with Platypus or similar
- [ ] Add shell completion scripts (bash, zsh, fish)

## Security Considerations
- [ ] Add code signing for macOS binary (requires Apple Developer account)
- [ ] Consider sandboxing options
- [ ] Review extension permissions (currently has access to perplexity.ai only)

## Documentation Needs
- [ ] Create CONTRIBUTING.md if accepting PRs
- [ ] Add CHANGELOG.md for version tracking
- [ ] Create GitHub wiki for advanced usage
- [ ] Add troubleshooting guide for common issues

## Monitoring
- [ ] Set up GitHub Actions status badge in README
- [ ] Consider adding download counter
- [ ] Track GitHub issues for user feedback

## Notes
- The embedded Chrome extension approach is working but unusual - most CLIs that need extensions either bundle them separately or require manual installation
- Current implementation requires accessibility permissions which might be a friction point for some users
- The Warp terminal detection (process name "stable") is hardcoded - might need more terminal app mappings