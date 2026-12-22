# Local API and MCP feasibility

Design proposal only. ConvX does not start a server or register tools.

## Reuse

Shrink and CutOut have identical implementations of the HTTP server, job history, startup and workspace resolution in their Rust automation modules. Their MCP modules differ only in names and descriptions. Their Vue automation dialogs match byte for byte. Reuse these components and their test harness. Keep the conversion adapter in ConvX, like the other apps. The shared Rust dependencies include axum, rmcp, schemars, tokio and uuid.

## Proposed contract

| MCP tool | HTTP endpoint | Purpose |
| --- | --- | --- |
| convx_formats | GET /v1/formats | Report possible targets, package names and installation status for each extension. |
| convx_convert | POST /v1/conversions | Start one conversion and return a job ID. |
| convx_job_status | GET /v1/jobs/{id} | Return status, errors and all output paths with sizes. |
| convx_cancel_job | DELETE /v1/jobs/{id} | Request cancellation and discard incomplete results. |

Example request for a workspace containing a Word document

```json
{"input":"incoming/report.docx","target":"odt","output_dir":"converted"}
```

Use one file per request and let the client schedule the next file after completion. The initial server can retain the same 64-entry history and HTTP 409 busy response. A PDF exported as images must return a list of paths. A missing engine should produce a structured package_required error. Package installation and updates remain explicit desktop actions.

## Implementation work

1. Separate engine discovery from AppHandle. Use identical package roots and conversion rules with the GUI open or closed. Share the package lock with the GUI.
2. Add an automation adapter accepting input, target and optional output_dir. Resolve both paths inside the selected workspace. Never accept arbitrary converter commands or options.
3. Extend the runner to cancel the entire child process tree and stage multi-file output before commit. Keep MCP standard output free of converter logs. Review external references and file reads by each converter before enabling that format for automation. Workspace path checks alone do not sandbox native tools.
4. Reuse MCP over stdio with --mcp --root FOLDER. Start the optional HTTP service explicitly on loopback with a per-session bearer token and origin checks. Reuse the localized dialog and configuration copy action.
5. Test both protocols with the desktop closed, missing tools, invalid targets, multiple PDF pages, symlinks, collisions, concurrent package updates, cancellation and shutdown on all three platforms.

The transport work is small. Process cancellation, external resource handling and cross-platform testing are the main uncertainties. Treat this as a separate milestone after package management.
