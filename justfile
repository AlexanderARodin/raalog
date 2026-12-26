# TODO: upgrade 'just' version
# set no-cd := true

# System metadata evaluated once at startup
host := `hostname -s`
user := `id -un`


# # # # # # # # # # # # # # # # # # # # #
# print targets list
@help:
	just -f "{{justfile()}}" --list --list-submodules

# Full sync with remote repo
@sync: _pre_sync _commitall _pull _push
	# TODO: upgrade 'just' version
	#echo '<-- (\{\{recipe_name()}})'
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
@_commitall: _addall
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

