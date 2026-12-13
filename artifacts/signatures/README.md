# ArgusOS 0.2.0 keyless signatures

The Docker archives and the published Docker Hub images/manifest were signed with Cosign **v3.1.6** using GitHub
Actions OIDC and the public Sigstore transparency log. No long-lived private signing key exists.

## Archive signatures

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

## Registry image signatures

- Workflow: `.github/workflows/docker-publish.yml`
- Publication/signing run: <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122472161>
- Certificate identity: `https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-publish.yml@refs/heads/main`
- OIDC issuer: `https://token.actions.githubusercontent.com`
- Registry: `hamza27khan/argusos`

| Subject | Registry digest |
|---|---|
| AMD64 image | `sha256:91cffa63b413f7b1826afb2d141db99d83e515756cf282a6c822d07fb6b2728c` |
| ARM64 image | `sha256:2030d42f8f88a46133c2e1eb1af8fda07a8f1ee77c4a7cc46f582e8134ba6091` |
| Multi-arch manifest | `sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427` |

Verify with Cosign:

```bash
cosign verify-blob \
  --bundle argusos-amd64.tar.sigstore.json \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  argusos-amd64.tar

cosign verify \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-publish.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  hamza27khan/argusos@sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427
```

Independent verification with Cosign v3.1.6 returned **Verified OK** for both archives and all three registry
digests. The signed archive message digests equal the archive SHA-256 values.
