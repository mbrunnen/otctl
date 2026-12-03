# Spec sync

`openapi/ot-rest.yaml` is vendored from `openthread/ot-br-posix`.

- Upstream path: `src/rest/openapi.yaml`
- Forked at commit: `5b0d73192274a325a311e2569c5324d244beabaf`
- API title/version: Swagger OpenThread REST API, v0.6.0

## Local patches (do not lose these when re-syncing)

1. Content type `application/vnd.api+json` rewritten to `application/json` so progenitor models bodies as typed.
2. Added `operationId` to the 27 operations without one (`/node/*`, `/api/node`, `/.well-known/thread/br-rest`). Operations that existed before keep their earlier names, so the facade method names do not change.
3. `anyOf`-of-`$ref` unions changed to `oneOf` so progenitor emits enums.
4. Removed the `SparseFieldset` (`deepObject`) query parameter and its references.
5. Removed the `text/plain` (dataset TLV) request bodies from the dataset PUTs. otctl sets datasets via the JSON form only.
6. Removed `format: uuid` and `format: date-time` so the fields generate as plain `String` (avoids the uuid and chrono dependencies).
7. Removed `additionalProperties: false` from all schema definitions, as progenitor parses it as a boolean rather than a schema object.
8. De-duplicated `application/json` content entries created by patch 1, keeping the entry with a schema.
9. Removed the `text/plain` content type from responses to satisfy progenitor's single response type requirement.
10. One response type per class for progenitor: inline error responses without content become component `$ref`s (400 `BadRequestError`, 409 `ConflictError`); other inline error responses (504) are removed; the `204` responses of the dataset GETs are removed (the facade reads the datasets by hand and handles 204).
11. Removed OPTIONS operations, as reqwest has no `.options()` method.
12. Removed the `AcceptJsonApi` and `IfNoneMatchStar` header parameters and their references (the generated enums do not implement `TryFrom<HeaderValue>`).
13. Removed `pattern:` constraints from schemas and parameters to avoid the `regress` crate dependency.
14. Removed string default values from integer fields (`default: random`, `default: not set`).
15. Removed the `default:` values from `JoinerData.joinerId` (`"*"`) and `JoinerData.timeout` (`60`). Progenitor materialises schema defaults into every serialised body, so `joinerId: "*"` was sent alongside `eui`/`discerner` even though the spec declares the three mutually exclusive. Without the defaults the fields generate as `Option` and are omitted when unset; the CLI supplies the `"*"` wildcard explicitly instead.
16. Removed the `default:` values from the `ActiveDataset` properties (`networkKey`, `networkName`, `extPanId`, `meshLocalPrefix`, `pskc`, `channelMask`). Progenitor sent them in every `PUT /node/dataset/active` body, for example `networkKey: "random"`, and otbr-agent rejected the body with 400. The OTBR itself fills the keys that are not set.
17. `SimpleError` changed from an array of error objects to one error object. The border router sends one object, for example `{"title":"Unprocessable Content","status":422}`.

## Re-sync procedure

1. Fetch the new upstream `openapi.yaml`.
2. Re-apply the patches above.
3. Run `cargo build` and fix any new progenitor incompatibilities.
4. Update the commit SHA in this file and in the spec header comment.
