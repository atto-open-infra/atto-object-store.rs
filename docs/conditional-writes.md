# Conditional object-store contract

The reference backend supports atomic create-if-absent and replace-if-version-matches. A failed condition leaves the previous value unchanged. Versions are opaque provider-scoped equality tokens, not logical epochs or credentials. The in-memory backend issues distinct versions even for equal payloads; real providers need separate qualification for version reuse/ABA. Manifest content should encode monotonically increasing generations and ownership epochs to avoid identical-content replacement semantics.

A future S3/R2/GCS adapter must use provider-native preconditions, map ambiguous outcomes explicitly, and pass competing-writer and retry tests. A local memory reference cannot demonstrate real object-store atomicity, durability or recovery. No unconditional overwrite is exposed.
