# Signing the Windows and Mac builds

`desktop-release.yml` signs both builds as soon as the secrets below exist, and leaves them unsigned until then. Written December 2026; the signing steps have not run yet, because they need the accounts.

Set these under GitHub, Settings, Secrets and variables, Actions.

## Mac (needed to sell on Steam)

Steam takes only notarized Mac apps. Costs 99 USD a year.

1. Join the [Apple Developer Program](https://developer.apple.com/programs/enroll/). As an individual, the seller name is your legal name. As a company you need a D-U-N-S number first.
2. In Certificates, create a **Developer ID Application** certificate. Export it with its private key from Keychain Access as a `.p12` with a password.
3. In App Store Connect, Users and Access, Integrations, create a team API key with the Developer role. Download the `.p8` file (offered once).
4. Add the secrets:

| Secret | Value |
| --- | --- |
| `MAC_CERT_P12` | `base64 -i certificate.p12` |
| `MAC_CERT_PASSWORD` | the password of the `.p12` |
| `NOTARY_KEY_P8` | `base64 -i AuthKey_XXXX.p8` |
| `NOTARY_KEY_ID` | the key's ID |
| `NOTARY_ISSUER_ID` | the issuer ID shown above the keys |

`tools/sign-mac.sh` signs with the two entitlements Steam asks for (`rust/desktop/macos.entitlements`), sends the app to Apple, waits, and staples the answer. In Steamworks, tick "App Bundles Are Notarized" and "64 Bit Binaries Included", and Apple silicon only.

## Windows (for the download outside Steam)

Azure Artifact Signing costs about 10 USD a month. Individuals must live in the United States or Canada; companies can also be in the EU, the UK and some other countries. Elsewhere, buy an OV certificate (150 to 300 USD a year), which needs a different step in the workflow. Signing does not remove the SmartScreen warning at once: the warning fades as the signed game gathers downloads.

1. Open a paid Azure subscription. For an individual, the billing account type must be Individual, with the name and address on your ID.
2. Register the `Microsoft.CodeSigning` provider, create an Artifact Signing account, and give yourself the role **Artifact Signing Identity Verifier**.
3. Create an identity validation (Individual, Public). It takes 1 to 30 business days.
4. Create a **Public Trust** certificate profile.
5. In Microsoft Entra, create an app registration with a client secret, and give it the role **Artifact Signing Certificate Profile Signer** on the signing account.
6. Add these:

| Kind | Name | Value |
| --- | --- | --- |
| Secret | `AZURE_TENANT_ID` | the directory ID |
| Secret | `AZURE_CLIENT_ID` | the app registration's ID |
| Secret | `AZURE_CLIENT_SECRET` | its client secret |
| Variable | `AZURE_SIGNING_ENDPOINT` | such as `https://eus.codesigning.azure.net/`, for your region |
| Variable | `AZURE_SIGNING_ACCOUNT` | the signing account's name |
| Variable | `AZURE_SIGNING_PROFILE` | the certificate profile's name |

## Check it

Run the `desktop-release` workflow by hand on a branch (it publishes when started by hand, so do it when `desktop-latest` may change), or add the `run-tests` label to a pull request, which builds and signs without publishing. Then:

- Mac: `spctl --assess --type execute -v "Faultline 2030.app"` says `source=Notarized Developer ID`.
- Windows: Properties, Digital Signatures, shows your name.
