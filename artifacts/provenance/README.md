# ArgusOS 0.2.0 build provenance

- Source commit: `c586a1c16cacea5d0f1bcd6d8751096ab73a482e`
- Docker validation run: <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49112142669>
- Workflow: `.github/workflows/docker-validation.yml`
- Predicate: SLSA v1 (`https://slsa.dev/provenance/v1`)
- Signer identity: `https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-validation.yml@refs/heads/main`
- OIDC issuer: `https://token.actions.githubusercontent.com`
- Transparency log: `https://rekor.sigstore.dev`
- Source visibility at signing: `public`

| Archive | SHA-256 |
|---|---|
| `argusos-amd64.tar` | `6a5b7da1735bcf78b237fcb9a6d6ef045853ac9811a38cdf21c405571d558790` |
| `argusos-arm64.tar` | `bbe48882491957629c6cd4f852e8d968334bb920582946849156a69befad68db` |

Verify with GitHub CLI:

```bash
gh attestation verify argusos-amd64.tar --repo MHK-ctrl/ArgusOS
gh attestation verify argusos-arm64.tar --repo MHK-ctrl/ArgusOS
```

The attestation subject digest must equal the archive SHA-256 above. Verification was performed on 2026-12-13 with `gh` 2.97.0; both archives returned a valid SLSA v1 statement bound to the commit and workflow identity listed here. Keyless archive signatures were also executed and verified. The published Docker Hub images and multi-arch manifest have separately verified keyless signatures; see `artifacts/signatures/`.
