# ArgusOS 0.2.0 keyless archive signatures

Both Docker archives were signed with Cosign **v3.1.6** using GitHub Actions OIDC and the public Sigstore
transparency log. No long-lived private key exists.

- Workflow: `.github/workflows/sign-release.yml`
- Signing run: <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49114984532>
- Source commit: `d98854c40278c885daf7dfd4e57b8e5759aef97a`
- Certificate identity: `https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main`
- OIDC issuer: `https://token.actions.githubusercontent.com`
- Certificate issuer: `CN=sigstore-intermediate,O=sigstore.dev`
- Bundle format: `application/vnd.dev.sigstore.bundle.v0.3+json`

| Archive | SHA-256 | Sigstore log index | Integrated time |
|---|---|---:|---|
| `argusos-amd64.tar` | `6a5b7da1735bcf78b237fcb9a6d6ef045853ac9811a38cdf21c405571d558790` | 4376477167 | 2026-12-13T13:23:42Z |
| `argusos-arm64.tar` | `bbe48882491957629c6cd4f852e8d968334bb920582946849156a69befad68db` | 4376478064 | 2026-12-13T13:23:46Z |

Verify with Cosign:

```bash
cosign verify-blob \
  --bundle argusos-amd64.tar.sigstore.json \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  argusos-amd64.tar

cosign verify-blob \
  --bundle argusos-arm64.tar.sigstore.json \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  argusos-arm64.tar
```

Independent verification with `cosign v3.1.6` returned **Verified OK** for both archives. The signed message digest
equals the archive SHA-256 above.

No Docker image signature exists because no image has been pushed to a registry. Archive signatures do not sign a
registry image or a mutable tag.
