# macOS release procedure

Development, documentation, Git operations and GitHub Actions are managed on nyarch-pc.
Native compilation runs only on GitHub's macOS runner. The hada Mac is used only
for signing, notarization, stapling, verification and the necessary packaging.
Never export its signing key, certificate or notarization credentials to Linux or CI.

## Build

1. Update the version together in `package.json`, `package-lock.json` (including
   the root package), `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and the
   `app` entry in `src-tauri/Cargo.lock`.
2. Review and commit the changes. Push the reviewed revision and run **Build release
   candidates** for that revision. Tags also trigger candidate builds, never publication.
3. Confirm both target jobs succeeded and record the run URL and exact commit.
   The build uses `--no-sign`; Developer ID signing happens only on the hada Mac.
   Download their unsigned ZIP artifacts. They are intermediate inputs, not releases.
   `npm run build` no longer overwrites signatures with an ad-hoc signature.

## Sign and notarize

Verify `ssh mac-harness` reaches user `hada`, home `/Users/hada`, on the current
hada Mac. `/Volumes/DATA` must be mounted. Work only under
`/Volumes/DATA/tmp/peach-leaf-release-20261204/`; do not touch the Mac source checkout.
Use separate directories for the two architectures. No compilation occurs here.

- Extract each ZIP using `/usr/bin/ditto`. Inspect the app's version, executable
  architecture and nested code before signing.
- Sign nested code inside-out if present, then the app, using `/usr/bin/codesign`
  with `--force --options runtime --timestamp --sign` and the identity
  `Developer ID Application: eunkyu lee (WBL49792F2)`.
  Do not use ad-hoc signing or `--deep` as a signing shortcut. Do not add unrelated
  entitlements or provisioning profiles.
- Verify with `/usr/bin/codesign --verify --deep --strict --verbose=2` and inspect
  `/usr/bin/codesign -dvvv` for the authority, team, hardened runtime and timestamp.
- Use an existing local keychain profile with `/usr/bin/xcrun notarytool`.
  Never print credential contents. If the profile is missing, request that the
  user configure credentials on the Mac; do not claim notarization succeeded.
- ZIP the signed app with `ditto`, submit using `notarytool submit --keychain-profile
  PROFILE --wait`, require `Accepted`, then staple and validate the app with
  `/usr/bin/xcrun stapler staple` and `stapler validate`.
- Package the stapled app and an Applications symlink in a compressed read-only
  DMG using `/usr/bin/hdiutil`. Name it `PeachLeaf_VERSION_aarch64.dmg` or
  `PeachLeaf_VERSION_x64.dmg` as appropriate. Sign the DMG, submit it for
  notarization, require `Accepted`, then staple and validate it.
- Require `/usr/sbin/spctl --assess --type execute --verbose=4 APP` and
  `/usr/sbin/spctl --assess --type open --context context:primary-signature
  --verbose=4 DMG` to succeed. Mount the DMG read-only, copy the app to an isolated
  verification directory using `ditto`, and recheck version, architecture,
  signature, stapling and Gatekeeper assessment. Detach the mounted image.
  This verifies installation packaging; report any unperformed GUI launch or
  architecture-specific execution checks separately.

A locked keychain, denied signing access, missing volume or failed notarization is
a release blocker. Do not bypass it. Save verification logs and submission IDs
without secrets in the release working directory.

## Publish

Return only the final verified DMGs and non-secret verification evidence to nyarch.
Compute `SHA256SUMS` there **after** stapling and all artifact modifications.
Create a draft release at the reviewed build commit with both final DMGs and
`SHA256SUMS`. Do not upload intermediate ZIPs or unsigned apps. Match release notes
and both READMEs to actual signature, notarization, architecture and test evidence.
Publish only after the review gate and verification pass. Download the published
assets again and check their SHA-256 against the local final artifacts. Record the
tag, commit, release URL, Actions run and validation limitations.

References: [Tauri signing](https://v2.tauri.app/distribute/sign/macos/),
[Apple notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow/).
