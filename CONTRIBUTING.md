# Contributing to cerise

cerise is a clean-room implementation. These rules apply to every contributor,
human or AI agent.

## Never

- Copy, paste, open, consult or upload any file from Apple's SDKs, Xcode,
  Simulator runtimes, device firmware or other Apple-licensed material,
  including headers, `.tbd` files, `.swiftinterface` files and module maps.
- Give such files to an AI agent, or paste excerpts of them into prompts,
  issues or pull requests.
- Reproduce Apple's header comments or documentation text.

## Allowed sources

- Apple's public developer documentation (developer.apple.com), used for API
  names, signatures and behaviour, written in your own words.
- Public, open-source projects under compatible licences (credit them).
- Observing the public behaviour of shipped APIs and binaries from the outside.

## Every change

- Each declaration needs a matching symbol or Objective-C class in the right
  `.tbd`, with the install name iOS uses.
- Say in the pull request which public sources you used.
