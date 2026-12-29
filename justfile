
# # # # # # # # # # # # # # # # # # # # #
# print targets list
@help:
	just -f "{{justfile()}}" --list --list-submodules


# # # # # # # # # # # # # # # # # # # # #

@allin-tests:
	cargo test --workspace

@fmt-check:
	cargo fmt --all -- --check

@clippy:
	cargo clippy --workspace --all-targets -- -D warnings

# Run all checks before finishing
@verify: fmt-check clippy allin-tests


# System metadata evaluated once at startup
host := `hostname -s`
user := `id -un`


# Full sync with remote repo
@sync: _pre_sync commitall _pull _push

@_pre_sync:
	echo '--> (sync)'

# Pull changes from remote
@_pull:
	echo '--> PULL from GitHub..'
	git pull
# Push local commits to remote
@_push:
	echo '--> PUSH to GitHub..'
	git push
# Commit staged changes if index is not empty
@commitall: _addall
	echo '--> COMMIT if differs..'
	if ! git diff --cached --quiet; then \
		git commit \
			-m "sync [{{user}}@{{host}}]" \
			-m "$(git status -s)"; \
	else \
		echo '--- nothing to commit'; \
	fi
# Stage all changes in working tree
@_addall:
	echo '--> ADD-ALL..'
	git add .

