# mix: agent guide

## Flup GitHub workflow

- Issue first, in the repo that owns the work, with exactly one `priority:` label.
- Branch `<type>/<issue#>-<slug>` from `dev`, commit with Conventional Commits, open a draft PR to `dev` with `Closes #N`, and pass checks.
- Promote with a PR `dev` → `main`, which requires one approval and the configured CI checks. Organization admins have "Always allow" bypass; other contributors cannot bypass. Agents take the PR path unless the user asks for a bypass.
- Cross-repo work: the providing repo owns the issue, labelled `cross-repo` and `consumer: <repo>`; consumers link it as `org/repo#N`.
- The `omp` label is explicit opt-in to the local dispatcher, which reads GitHub issues only. Add it only when the user asks.
