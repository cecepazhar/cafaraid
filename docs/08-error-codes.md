# CAFaraid Error Code Registry

| Code | Domain | Description |
| --- | --- | --- |
| `FRD-AI-000` | `AI` | ai: sample error |
| `FRD-AI-001` | `AI` | ai: AI provider service is unavailable |
| `FRD-AI-002` | `AI` | ai: AI provider API key is not configured |
| `FRD-AI-003` | `AI` | ai: input or output violated system guardrails |
| `FRD-AI-004` | `AI` | ai: AI module is disabled |
| `FRD-AI-005` | `AI` | ai: unsupported AI provider |
| `FRD-AI-006` | `AI` | ai: user consent required for detailed context |
| `FRD-AI-007` | `AI` | ai: AI quota exceeded |
| `FRD-AI-008` | `AI` | ai: AI request timed out |
| `FRD-AI-009` | `AI` | ai: invalid AI base URL |
| `FRD-AUTH-000` | `AUTH` | auth: sample error |
| `FRD-AUTH-001` | `AUTH` | auth: unauthorized profile access |
| `FRD-AUTH-002` | `AUTH` | auth: invalid profile PIN |
| `FRD-AUTH-003` | `AUTH` | auth: insufficient role permissions |
| `FRD-CORE-501` | `CORE` | not implemented: example feature |
| `FRD-DATA-000` | `DATA` | data: sample error |
| `FRD-DATA-001` | `DATA` | data: unknown entity |
| `FRD-DATA-002` | `DATA` | data: unsupported export or import format |
| `FRD-DATA-003` | `DATA` | data: import file size exceeded limit |
| `FRD-DATA-004` | `DATA` | data: import row count exceeded limit |
| `FRD-DATA-005` | `DATA` | data: failed to parse import file |
| `FRD-DATA-006` | `DATA` | data: import row validation failed |
| `FRD-DATA-007` | `DATA` | data: natural key conflict during insert |
| `FRD-DB-000` | `DB` | database: sample error |
| `FRD-DB-001` | `DB` | database: database connection failed |
| `FRD-DB-002` | `DB` | database: database query execution failed |
| `FRD-DB-003` | `DB` | database: database migration failed |
| `FRD-DB-004` | `DB` | database: record not found |
| `FRD-DB-005` | `DB` | database: migration checksum does not match stored snapshot |
| `FRD-DB-006` | `DB` | database: database schema version is newer than the application understands |
| `FRD-FEATURE-000` | `FEATURE` | feature: sample error |
| `FRD-FEATURE-001` | `FEATURE` | feature: feature is disabled |
| `FRD-FEATURE-002` | `FEATURE` | feature: feature is locked and cannot be disabled |
| `FRD-FEATURE-003` | `FEATURE` | feature: feature flag not found |
| `FRD-FEATURE-004` | `FEATURE` | feature: cannot disable feature because predicate condition failed |
| `FRD-HTTP-000` | `HTTP` | http: sample error |
| `FRD-HTTP-001` | `HTTP` | http: invalid URL format |
| `FRD-HTTP-002` | `HTTP` | http: insecure HTTP disallowed for non-loopback host |
| `FRD-HTTP-003` | `HTTP` | http: HTTP request timed out |
| `FRD-HTTP-004` | `HTTP` | http: HTTP response body exceeded size cap |
| `FRD-HTTP-005` | `HTTP` | http: HTTP redirect to disallowed host refused |
| `FRD-HTTP-006` | `HTTP` | http: HTTP server returned error status |
| `FRD-HTTP-007` | `HTTP` | http: network connection failed |
| `FRD-IO-000` | `IO` | io: sample error |
| `FRD-IO-001` | `IO` | io: file not found |
| `FRD-IO-002` | `IO` | io: permission denied |
| `FRD-PRO-000` | `PRO` | pro: sample error |
| `FRD-PRO-001` | `PRO` | pro: feature requires active Pro license |
| `FRD-VALIDATION-000` | `VALIDATION` | validation: sample error |
| `FRD-VALIDATION-001` | `VALIDATION` | validation: field cannot be empty |
| `FRD-VALIDATION-002` | `VALIDATION` | validation: invalid field format |
| `FRD-VAULT-000` | `VAULT` | vault: sample error |
| `FRD-VAULT-001` | `VAULT` | vault: vault is locked |
| `FRD-VAULT-002` | `VAULT` | vault: vault is already unlocked |
| `FRD-VAULT-003` | `VAULT` | vault: invalid master password |
| `FRD-VAULT-004` | `VAULT` | vault: account is temporarily locked out due to too many failed attempts |
| `FRD-VAULT-005` | `VAULT` | vault: vault database header is corrupted |
| `FRD-VAULT-006` | `VAULT` | vault: recovery code has not been confirmed |
| `FRD-VAULT-007` | `VAULT` | vault: master password reset is required |
| `FRD-VAULT-008` | `VAULT` | vault: wrong master password |
| `FRD-VAULT-009` | `VAULT` | vault: wrong recovery code |
| `FRD-VAULT-010` | `VAULT` | vault: legacy vault format detected |
