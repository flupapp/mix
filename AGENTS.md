# mix: agent guide

## Flup GitHub workflow

- Issue first, in the repo that owns the work, with exactly one `priority:` label.
- Branch `<type>/<issue#>-<slug>` from `dev`, commit with Conventional Commits, open a draft PR to `dev` with `Closes #N`, and pass checks.
- Promote with a PR `dev` → `main`, which requires the configured CI checks and no approval: contributors merge their own passing PRs. Organization admins may bypass if needed. Agents take the PR path unless the user asks for a bypass.
- Cross-repo work: the providing repo owns the issue, labelled `cross-repo` and `consumer: <repo>`; consumers link it as `org/repo#N`.
- The `omp` label is explicit opt-in to the local dispatcher, which reads GitHub issues only. Add it only when the user asks.

### Stacked PRs

Stack dependent changes within one repo (`gh extension install github/gh-stack`); independent changes target `dev` separately.

- One concern per layer. A layer depends only on itself or lower layers. All layers live in the same repo.
- `gh stack init --base dev <branch>` (the default trunk is the default branch), then commit; `gh stack add <branch>` from the top layer for the next one.
- `gh stack submit --auto` pushes and opens draft PRs; then set each body, with `Closes #N`, via `gh pr edit`.
- `gh stack view --short` shows the stack. After changing a lower layer, `gh stack rebase` then `gh stack push`; `gh stack sync` also pulls remote and merge state.
- Merge bottom-up: `gh stack merge <pr> --squash` merges that PR and every layer below it.

## Flup workflow

- Feature PRs target `dev`, the default branch. Release is a PR from `dev` to `main` that requires the configured checks and no approval. Never open feature PRs to `main`.
- Start every change from an issue with exactly one `priority:` label. Label it `status: in progress` when work starts.
- Branch as `<type>/<issue#>-<slug>` from `dev`. Commit with Conventional Commits. Open a draft PR to `dev` with `Closes #N`, and pass checks.
- Secrets are managed outside this repository. Never commit, print, or log secret values, and never set secrets by hand in hosting or CI.
