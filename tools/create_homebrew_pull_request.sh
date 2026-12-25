#!/bin/sh

set -e

repository=pen-lang/homebrew-pen
branch=chore/version
temporary_branch=$branch-commit
file=Formula/pen.rb
title='Bump version'

reset_branch() (
  gh api --silent -X PATCH repos/$repository/git/refs/heads/$1 -f sha=$2 -F force=true ||
    gh api --silent repos/$repository/git/refs -f ref=refs/heads/$1 -f sha=$2
)

[ $# -eq 1 ]

cd $1

if git diff --quiet $file; then
  exit
fi

base=$(git rev-parse HEAD)

# GitHub closes an open pull request when its branch is reset to its base.
# So the signed commit is created on another branch first.
reset_branch $temporary_branch $base
trap 'gh api --silent -X DELETE repos/$repository/git/refs/heads/$temporary_branch || true' EXIT

commit=$(
  gh api graphql \
    -f query='
      mutation($input: CreateCommitOnBranchInput!) {
        createCommitOnBranch(input: $input) {
          commit {
            oid
          }
        }
      }
    ' \
    -f "input[branch][repositoryNameWithOwner]=$repository" \
    -f "input[branch][branchName]=$temporary_branch" \
    -f "input[expectedHeadOid]=$base" \
    -f "input[message][headline]=$title" \
    -f "input[fileChanges][additions][][path]=$file" \
    -f "input[fileChanges][additions][][contents]=$(base64 <$file | tr -d '\n')" \
    --jq .data.createCommitOnBranch.commit.oid
)

reset_branch $branch $commit

pull_request_count=$(gh api "repos/$repository/pulls?head=${repository%/*}:$branch" --jq length)

if [ $pull_request_count -eq 0 ]; then
  gh pr create --repo $repository --base main --head $branch --title "$title" --body ''
fi
