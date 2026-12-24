# Releasing SpriteStudio-SDK

Maintainers only. Contributors do not run any of this — see [CONTRIBUTING.md](./CONTRIBUTING.md).

## Cutting a release

Anyone with the Write role on this repository can cut a release: every step is a branch, a pull request, a tag, a workflow run or a Release, the signing credentials are organization secrets, and crates.io trusts the release workflow itself, so nothing depends on whose machine runs it. You need `git`, `gh` 2.87 or later (run `gh auth login` once), a Rust toolchain and Python 3. The repository needs GitHub Pages enabled with GitHub Actions as its source, and a `v*` tag rule on its `github-pages` environment, or publishing a Release deploys nothing; both are settings a repository admin makes. The commands are bash: in zsh, run `setopt interactive_comments` first, so that the `#` comments are not taken as arguments; on Windows, use Git Bash. Steps 1, 4 and 8 switch branches, so run them in a checkout of their own — a clone, or one made with `git worktree add` — not in one where other work is going on.

A release is a tag on `main`, pushed first and built second. The version is written in one place, `[workspace.package] version` in the root `Cargo.toml`: `scripts/release-version.sh` prints it, the tag is `v` followed by it, and the release build refuses a tag that disagrees — the six Players that download the SDK pin that tag. Branches follow git-flow: `develop` integrates, `main` holds released commits only, and `release/X.Y` lives for one release — cut from `develop` when the release ships `develop`'s work, or from the line's latest tag when it ships only fixes on top of it, and deleted once the release is out.

Every block runs as written in a new shell: it works out what it needs from the checkout, git and GitHub. The one value set by hand is the version being released, written `<version>` in steps 1 and 2 — fill it in, as in `7.0.1`; left as it is, the line stops with a syntax error. A value that would not stop a command by itself when empty is read as `${VAR:?}`: an empty `OLD` in step 2, for one, would match every `""` in the repository.

An agent can run every block, but a person sorts the scan's summary in step 3, and three steps are a person's: the merge in step 4, which puts the release on `main`, and steps 6 and 7, which publish the Release and the crates for good.

### 1. Branch

A release that ships `develop`'s work is cut from `develop`: a new `X.Y`, or `7.0.0` after `7.0.0-beta.1`. A patch release ships only fixes: it is cut from the line's latest tag, and its fixes are committed or cherry-picked onto it. Either way, an earlier `release/X.Y` that is still there is replaced. Run the block that fits.

For `develop`'s work:

```bash
VERSION=<version>
BRANCH=release/$(echo "${VERSION:?}" | cut -d. -f1,2)
git fetch origin &&
  git switch -C "$BRANCH" origin/develop
```

For a patch:

```bash
VERSION=<version>
BRANCH=release/$(echo "${VERSION:?}" | cut -d. -f1,2)
git fetch origin --tags &&
  BASE=$(git -c versionsort.suffix=- tag --list "v${BRANCH#release/}.*" --sort=-v:refname | head -n 1) &&   # the line's latest tag
  git switch -C "$BRANCH" "${BASE:?}"
```

Then bring the dependencies up to date, in a commit of its own: `cargo update` moves `Cargo.lock`, which the release binaries are built from, to the newest versions the manifests' ranges allow. A new major version changes code, and goes in an ordinary pull request into `develop` of its own rather than here.

```bash
cargo update
git commit -m "chore(deps): update within their ranges" -- Cargo.lock   # nothing to commit when nothing moved
```

### 2. Version and changelog

In one commit. Replace the previous version wherever it is written as a quoted string — the `[workspace.package]` line, the four `[workspace.dependencies]` requirements, the crate READMEs — and let cargo rewrite `Cargo.lock`, which CI builds `--locked`. `tests/` is left out: its SpriteStudio projects write the editor's version as a quoted string too, in their `editorVersion` attributes. `<version>` is the one from step 1.

```bash
VERSION=<version>
export OLD=$(scripts/release-version.sh) VERSION="${VERSION:?}"
git grep -lF "\"${OLD:?}\"" -- ':!CHANGELOG.md' ':!Cargo.lock' ':!tests' | xargs perl -pi -e 's/"\Q$ENV{OLD}\E"/"$ENV{VERSION}"/g'
cargo update --workspace
```

Before dating it, read `## [Unreleased]` in `CHANGELOG.md` against what reached this branch since the last release, which the next block lists. Add an entry for a change users will notice that has none. An entry for a fix to a change made since the last release describes a problem no release had: fold it into that change's entry. Take out the entry for a change that was reverted.

```bash
git log --first-parent --format='%s%n%w(0,4,4)%b' "$(git describe --tags --abbrev=0)"..HEAD
```

Then date the version's heading in `CHANGELOG.md` as `## [X.Y.Z] - YYYY-MM-DD`, adding the heading if the version has none yet, look over the change, and commit it:

```bash
git diff
git commit -am "chore(release): v$(scripts/release-version.sh)"
```

### 3. Pull request and QA build

Open the pull request into `main`:

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git push -u origin "${BRANCH:?}"
gh pr create -B main -H "${BRANCH:?}" --title "Release v$(scripts/release-version.sh)" --body ""
```

Then dispatch the release workflow from the branch. A run from a branch builds, signs and assembles every platform exactly as the release will, keeps the zips on the run (`spritestudio-sdk-release-dist`), and creates no Release. Fix anything on the branch and run this block again, until the run, the pull request's CI and the documentation build below all pass.

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git push origin "${BRANCH:?}" &&
  RUN=$(gh workflow run release.yml --ref "${BRANCH:?}" | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

A run from a `release/` branch or a `v*` tag needs the signing secrets: without one, the macOS or iOS job fails at its first step and names what is missing. No change on the branch fixes that: the organization's signing secrets are not reaching this repository. An organization owner decides which repositories they reach. Dispatch again once they do. A run from any other branch skips signing or notarization instead, says so in the log, and passes.

The release pull request's CI builds the documentation site, but `pages.yml` builds it again from the tag after the Release is published, where a fault in a page cannot be fixed by re-running it. Build it here as `pages.yml` will:

```bash
scripts/build-pages.sh                            # both locales --strict, then rustdoc at /api/
```

Last, scan the branch for code that carries someone else's copyright or license. `provenance.yml` runs ScanCode, which finds copyright and license notices, and keeps its report and a summary on the run (`provenance`); the block downloads them into `qa/<run ID>` and prints the summary. **A person sorts what the summary lists.** A notice of the earlier SpriteStudio Players and SDK marks our own code. Anything else is rewritten, unless its license, read at its source, is compatible with BSD-3-Clause and the code keeps the notice that license asks for. After any change on the branch, run the block again.

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git push origin "${BRANCH:?}" &&
  RUN=$(gh workflow run provenance.yml --ref "${BRANCH:?}" | sed 's|.*/||') &&
  gh run watch "${RUN:?}" --exit-status &&
  gh run download "${RUN:?}" -n provenance -D "qa/$RUN" &&
  cat "qa/$RUN/summary.md"
```

### 4. Merge and tag

Merge with a merge commit, never a squash or a rebase, so that `main` keeps the commits the QA build built rather than copies of them. Before merging, check that a QA run built the branch's head green, and that merging it changes nothing in its tree. If it would, `main` holds changes the branch does not, and the tag would go on a tree no QA run built: merge `main` into the branch and go back to step 3. The block below fails when either check does not hold.

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git fetch origin &&
  SHA=$(git rev-parse --verify -q "origin/${BRANCH:?}") &&
  gh run list -w release.yml -c "${SHA:?}" -s success -L 1 | grep . &&                                             # must list a run
  git diff --exit-code --stat "origin/${BRANCH:?}" "$(git merge-tree --write-tree origin/main "origin/$BRANCH")"   # must print nothing
```

**A person runs the merge**, which puts the release on `main`: choose **Create a merge commit** on the pull request's page, or run

```bash
BRANCH=$(git branch --show-current | grep '^release/')
gh pr merge "${BRANCH:?}" --merge
```

Then tag `main`. The tag goes on the merge commit only when its tree is the branch's, which `git diff` confirms by printing nothing:

```bash
git switch main && git pull --ff-only &&
  git diff --stat --exit-code HEAD^2 HEAD &&
  TAG=v$(scripts/release-version.sh) &&
  git tag -a "$TAG" -m "$TAG" && git push origin "$TAG"
```

### 5. Build the Release

Dispatch from the tag on `main`. The run creates a **draft** Release carrying every zip, `SHA256SUMS` and generated notes; nothing is public yet. As in step 3, a missing signing secret fails the run.

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
RUN=$(gh workflow run release.yml --ref "${TAG:?}" -f upload_release=true | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

Nothing passes the tag around: `build-release.sh` reads `GITHUB_REF_NAME`, or the tag `HEAD` is checked out at, and stamps it into every archive's `VERSION`. A tag that already has a Release, draft or published, keeps it as it is: the run builds, says so in a notice and creates nothing, so delete a draft before dispatching again ([Undoing a release](#undoing-a-release)). With `-f upload_release=false` a run from the tag only builds, its files kept on the run.

### 6. Publish

**A person runs this step**: the notes are a judgment, and a published Release is permanent. Open the draft on the [Releases](https://github.com/cri-middleware/SpriteStudio-SDK/releases) page, check that `SHA256SUMS` and every file it lists are attached — the `spritestudio-sdk-*-libs.zip` and the `ssconverter-cli-*.zip` — edit the notes, and **Publish release** as the draft is marked: `scripts/release-channel.sh` made it a pre-release when a full release is already tagged, and left it to become Latest otherwise. Only a Release that becomes Latest deploys the site.

Publishing also starts `pages.yml`, which deploys the [documentation site](https://cri-middleware.github.io/SpriteStudio-SDK/). Watch the run through, then open the site; the block waits up to a minute for the run, which appears a few seconds after the Release is published. A failed run leaves the Release published and the site as it was. Once the cause is fixed, re-run it with `gh run rerun <run-id>`, the run the block watched; a re-run builds the same tag.

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do
  RUN=$(gh run list -w pages.yml -b "${TAG:?}" -L 1 --json databaseId -q '.[0].databaseId')
  [ -n "$RUN" ] && break
  sleep 5
done
gh run watch "${RUN:?}" --exit-status
```

### 7. Publish the crates

**A person runs this step**: a version on crates.io is permanent — crates.io never lets its number be used again. Dispatch the release workflow from the tag with `publish_crates`. The run builds none of the platforms: it publishes every crate of the workspace not marked `publish = false`, each after the ones it depends on, and fails before uploading anything unless the tag's Release is published.

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
RUN=$(gh workflow run release.yml --ref "${TAG:?}" -f publish_crates=true | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

No token is stored: crates.io gives the run one that lasts 30 minutes, because each crate names this workflow as its Trusted Publisher. An owner of the crate sets that once per crate, on crates.io under the crate's Settings → Trusted Publishing: repository owner `cri-middleware`, repository name `SpriteStudio-SDK`, workflow filename `release.yml`, no environment. A crate without it fails the run.

A run that stops partway leaves what it uploaded published. Once the cause is fixed, run the block again: it skips the crates already there.

A crate that is not on crates.io yet cannot have a Trusted Publisher, so a person publishes its first version from the tag with `cargo publish -p <crate> --locked` and a crates.io token of their own that has the `publish-new` scope, before the block above, and becomes its only owner. Right after, set its Trusted Publisher, and with a token that has the `change-owners` scope, add the team as an owner with the block below, which only a member of the team can run, and a second person too, with `cargo owner --add` and their crates.io login: the team can publish and yank but not change owners, and crates.io never leaves a crate without a person among its owners.

```bash
CRATE=<crate>
read -rs CARGO_REGISTRY_TOKEN && export CARGO_REGISTRY_TOKEN="${CARGO_REGISTRY_TOKEN:?}" &&   # paste the token
  cargo owner --add github:cri-middleware:spritestudio "${CRATE:?}"
```

### 8. Merge back

Merge `main` into `develop`. After a patch release this conflicts where `develop` has moved on: keep `develop`'s version and its `Unreleased` heading, with the patch's section below it. The block merges on a detached `origin/develop`, so it runs in a worktree whichever branch the other checkouts hold, and a conflict stops it there: resolve it, `git commit`, and run the block's two `git push` lines. When the next version is decided, open it on `develop` the way step 2 does, under a `## [X.Y.Z] - Unreleased` heading.

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
git switch --detach origin/develop &&
  git merge --no-ff -m "Merge branch 'main' into develop" origin/main &&
  git push origin HEAD:develop &&
  git push origin --delete "release/$(echo "${TAG:?}" | sed 's/^v//' | cut -d. -f1,2)"
```

If the button on its pull request already deleted the release branch, the last line only reports that the branch does not exist. Nothing needs it afterwards: the line's next release cuts it again in step 1.

## Patching an earlier line

Fixes go to the latest release (SECURITY.md). When one has to reach an earlier line on request, as 7.0.2 after 7.1.0, `main` and `develop` carry the newer line, so the release differs from the one above in four places, and the blocks below run on the release branch.

1. **Steps 1 to 3, without the pull request.** Step 1's patch block cuts `release/X.Y` from the line's latest tag. Commit or cherry-pick the fix onto it, set the version and date its changelog section as step 2 does, and run step 3 but leave out its `gh pr create`: nothing of this line goes into `main`.
2. **The tag goes on the branch.** Once step 3's runs are green, the first block below tags the head of `release/X.Y`.
3. **Build it, and publish it as an earlier line.** `scripts/release-channel.sh` calls the release `old`: the draft is not a pre-release, its generated notes start from the full release before it in that line, and `pages.yml` deploys nothing for it. Publish the Release with the third block, not from the Releases page, whose default would make it Latest. The fourth, run before leaving the branch, then publishes the crates as step 7 does, from the tag on the branch; crates.io keeps the newer line as their default version.
4. **No merge back.** Cherry-pick the fix onto `develop` if it still needs it; the third block deletes `release/X.Y`.

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git pull --ff-only origin "${BRANCH:?}" &&
  TAG=v$(scripts/release-version.sh) &&
  git tag -a "$TAG" -m "$TAG" && git push origin "$TAG"
```

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' HEAD)
RUN=$(gh workflow run release.yml --ref "${TAG:?}" -f upload_release=true | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' HEAD)
BRANCH=$(git branch --show-current | grep '^release/')
gh release edit "${TAG:?}" --draft=false --latest=false &&
  git push origin --delete "${BRANCH:?}"
```

```bash
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' HEAD)   # the tag the branch's head is on
RUN=$(gh workflow run release.yml --ref "${TAG:?}" -f publish_crates=true | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

## Undoing a release

Until the Release is published, it can be undone. The draft goes first, if the run made one:

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
gh release delete "${TAG:?}" --yes
```

A run that failed for a transient reason is then dispatched again from the same tag, with step 5's block. A fault that needs new commits takes the tag down too, on GitHub and here; then fix it on the branch — restore it from its pull request if it was deleted — and go back to step 3.

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
git push origin ":refs/tags/${TAG:?}" && git tag -d "${TAG:?}"
```

**Once published, the tag and its assets are permanent** — six Players download them by that tag — so a fix is a new patch version. So are the crates: crates.io neither replaces nor deletes a version. It can only be yanked, with `cargo yank --version <version> <crate>` and a token that has the `yank` scope, which stops new lockfiles from resolving to it and leaves those that already have as they are.

## Replaying the packaging

`scripts/build-release.sh` is the packaging phase on its own and builds nothing, so a run's artifacts replay through it in seconds — any run from the last week, as the workflow keeps them for seven days. `<run-id>` is that run's ID. The block checks out the commit the run built first, because the script reads the tag it stamps into `VERSION` from the checkout.

```bash
RUN=<run-id>
git checkout "$(gh run view "${RUN:?}" --json headSha -q .headSha)" &&
  gh run download "${RUN:?}" -D artifacts &&
  scripts/build-release.sh
```

`verify=yes`, the default, re-opens the finished zips and checks what has broken releases before: an empty archive, a tree that lost the root layout the Players' `download-sdk.sh` navigate, a macOS `libssruntime.framework` whose version symlinks the zip dereferenced, a `SHA256SUMS` covering the wrong set.

<br>

---

# SpriteStudio-SDK のリリース手順

維持者向けです。コントリビューターがこの手順を実行することはありません（[CONTRIBUTING.md](./CONTRIBUTING.md) を参照してください）。

## リリースの手順

このリポジトリの Write ロールを持つ人なら誰でもリリースできます。どの手順もブランチ・プルリクエスト・タグ・ワークフローの実行・Release のいずれかです。署名の資格情報は組織の Secret で、crates.io はリリースワークフローそのものを信頼するので、誰の手元で実行しても結果は変わりません。必要なのは `git`、`gh` 2.87 以降（最初に一度 `gh auth login`）、Rust ツールチェーン、Python 3 です。リポジトリ側では、GitHub Pages を有効にしてソースを GitHub Actions にし、`github-pages` environment に `v*` のタグのルールを足しておく必要があります。どちらかが欠けると、Release を公開しても何もデプロイされません。どちらもリポジトリの admin が行う設定です。コマンドは bash です。zsh では、`#` のコメントが引数として渡されないよう、先に `setopt interactive_comments` を実行します。Windows では Git Bash を使います。手順 1・4・8 はブランチを切り替えるので、ほかの作業をしていない専用のチェックアウト（クローンか、`git worktree add` で作ったもの）で実行してください。

リリースは `main` 上のタグです。先にタグを push し、ビルドはその後です。バージョンが書かれているのはルートの `Cargo.toml` の `[workspace.package] version` の 1 か所だけで、`scripts/release-version.sh` がそれを出力し、タグはその頭に `v` を付けたものです。食い違うタグはリリースビルドが拒否します。SDK をダウンロードする 6 つの Player がこのタグにピンしています。ブランチは git-flow です。`develop` が統合ブランチで、`main` にはリリース済みのコミットだけが入ります。`release/X.Y` は 1 回のリリースの間だけ使います。`develop` の作業を出すリリースなら `develop` から、タグの上に修正だけを載せるリリースならその系統の最新のタグから切り、リリースが済んだら消します。

どのブロックも、新しいシェルで書かれたとおりに実行できます。必要なものはチェックアウト・git・GitHub から求めます。手で設定する値はリリースするバージョンだけで、手順 1 と 2 に `<version>` と書いてあります。`7.0.1` のように埋めてください。埋めずに実行すると、その行は構文エラーで止まります。空でもそれだけでは止まらない値は `${VAR:?}` で読みます。たとえば手順 2 の `OLD` が空だと、リポジトリ中の `""` すべてに一致してしまいます。

どのブロックもエージェントに実行させられますが、手順 3 の検査の一覧は人が仕分け、3 つの手順は人が行います。リリースを `main` に入れる手順 4 のマージと、Release とクレートを取り消せない形で公開する手順 6・7 です。

### 1. ブランチ

`develop` の作業を出すリリースは `develop` から切ります。新しい `X.Y` や、`7.0.0-beta.1` の後の `7.0.0` がこれに当たります。パッチリリースは修正だけを出すもので、その系統の最新のタグから切り、修正をそこへコミットするか cherry-pick します。どちらの場合も、以前の `release/X.Y` が残っていれば置き換えます。当てはまる方のブロックを実行します。

`develop` の作業を出すとき:

```bash
VERSION=<version>
BRANCH=release/$(echo "${VERSION:?}" | cut -d. -f1,2)
git fetch origin &&
  git switch -C "$BRANCH" origin/develop
```

パッチのとき:

```bash
VERSION=<version>
BRANCH=release/$(echo "${VERSION:?}" | cut -d. -f1,2)
git fetch origin --tags &&
  BASE=$(git -c versionsort.suffix=- tag --list "v${BRANCH#release/}.*" --sort=-v:refname | head -n 1) &&   # その系統の最新のタグ
  git switch -C "$BRANCH" "${BASE:?}"
```

続けて依存を最新にし、単独のコミットにします。`cargo update` は、リリースのバイナリのビルドに使う `Cargo.lock` を、マニフェストの範囲が許すいちばん新しい版に上げます。メジャーバージョンを上げるのはコードの変更なので、ここではなく`develop` への通常のプルリクエストで行います。

```bash
cargo update
git commit -m "chore(deps): update within their ranges" -- Cargo.lock   # 何も動かなければコミットするものは無い
```

### 2. バージョンと CHANGELOG

1 コミットで行います。前のバージョンが引用符付きの文字列として書かれている箇所 — `[workspace.package]` の行、`[workspace.dependencies]` の 4 つの要求、各クレートの README — をすべて置き換え、`Cargo.lock` を cargo に書き直させます（CI は `--locked` でビルドします）。`tests/` は対象から外します。そこにある SpriteStudio のプロジェクトも、`editorVersion` 属性にエディタのバージョンを引用符付きの文字列で書いているためです。`<version>` は手順 1 と同じものです。

```bash
VERSION=<version>
export OLD=$(scripts/release-version.sh) VERSION="${VERSION:?}"
git grep -lF "\"${OLD:?}\"" -- ':!CHANGELOG.md' ':!Cargo.lock' ':!tests' | xargs perl -pi -e 's/"\Q$ENV{OLD}\E"/"$ENV{VERSION}"/g'
cargo update --workspace
```

日付を入れる前に、`CHANGELOG.md` の `## [Unreleased]` を、前のリリースからこのブランチに入ったものと突き合わせます。次のブロックがそれを一覧にします。利用者に見える変更なのに項目が無ければ足します。前のリリースのあとに入れた変更をさらに直した修正は、どのリリースにも無かった問題の修正なので、その変更の項目に畳みます。revert した変更の項目は消します。

```bash
git log --first-parent --format='%s%n%w(0,4,4)%b' "$(git describe --tags --abbrev=0)"..HEAD
```

続けて `CHANGELOG.md` のそのバージョンの見出しに日付を入れ、`## [X.Y.Z] - YYYY-MM-DD` とします。そのバージョンの見出しがまだ無ければ足します。変更を見直してからコミットします。

```bash
git diff
git commit -am "chore(release): v$(scripts/release-version.sh)"
```

### 3. プルリクエストと QA ビルド

`main` へのプルリクエストを作ります。

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git push -u origin "${BRANCH:?}"
gh pr create -B main -H "${BRANCH:?}" --title "Release v$(scripts/release-version.sh)" --body ""
```

続けて、ブランチからリリースワークフローを実行します。ブランチからの実行では、すべてのプラットフォームをリリースと同じようにビルド・署名・組み立てし、zip を run に残し（`spritestudio-sdk-release-dist`）、Release は作りません。問題があればブランチで直し、このブロックをもう一度実行します。run、プルリクエストの CI、下のドキュメントのビルドがすべて通るまで繰り返します。

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git push origin "${BRANCH:?}" &&
  RUN=$(gh workflow run release.yml --ref "${BRANCH:?}" | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

`release/` ブランチや `v*` タグからの実行には署名の Secret が必要です。欠けていると、macOS か iOS のジョブが最初のステップで失敗し、足りない Secret の名前を出します。ブランチをどう変えてもこれは直りません。組織の署名用 Secret がこのリポジトリに届いていません。どのリポジトリに届けるかは組織のオーナーが決めます。届くようになったら実行し直してください。ほかのブランチからの実行では、署名や公証を飛ばし、その旨をログに出して成功します。

リリースのプルリクエストの CI もドキュメントサイトをビルドしますが、`pages.yml` は Release を公開した後にタグからもう一度ビルドするので、そこで見つかったページの不具合は再実行では直せません。ここで `pages.yml` と同じようにビルドしておきます。

```bash
scripts/build-pages.sh                            # 両ロケールを --strict でビルドし、/api/ に rustdoc を置く
```

最後に、他者の著作権やライセンスの付いたコードが無いかを、ブランチで検査します。`provenance.yml` は ScanCode で著作権表示とライセンスの記述を見つけ、報告と一覧を run に残します（`provenance`）。ブロックはそれを `qa/<run ID>` にダウンロードし、一覧を表示します。**一覧は人が仕分けます。** 以前の SpriteStudio の Player・SDK の表示が付いたコードは、自社のコードです。それ以外は書き直します。残せるのは、出所で確かめたライセンスが BSD-3-Clause と両立し、そのライセンスが求める表示をコードに残すときだけです。ブランチを変えたら、このブロックをもう一度実行します。

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git push origin "${BRANCH:?}" &&
  RUN=$(gh workflow run provenance.yml --ref "${BRANCH:?}" | sed 's|.*/||') &&
  gh run watch "${RUN:?}" --exit-status &&
  gh run download "${RUN:?}" -n provenance -D "qa/$RUN" &&
  cat "qa/$RUN/summary.md"
```

### 4. マージとタグ

マージはマージコミットで行い、squash や rebase は使いません。QA ビルドしたコミットの写しではなく、そのものを `main` に残すためです。マージの前に、ブランチの先頭を QA の run が緑でビルドしていること、マージしてもブランチのツリーが変わらないことを確かめます。変わるなら `main` にブランチの持たない変更があり、どの QA の run もビルドしていないツリーにタグが付きます。そのときは `main` をブランチへマージして手順 3 に戻ります。下のブロックは、どちらかが満たされなければ失敗します。

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git fetch origin &&
  SHA=$(git rev-parse --verify -q "origin/${BRANCH:?}") &&
  gh run list -w release.yml -c "${SHA:?}" -s success -L 1 | grep . &&                                             # run が 1 つ表示されること
  git diff --exit-code --stat "origin/${BRANCH:?}" "$(git merge-tree --write-tree origin/main "origin/$BRANCH")"   # 何も出力されないこと
```

**マージは人が行います。** リリースが `main` に入るためです。プルリクエストのページで **Create a merge commit** を選ぶか、次を実行します。

```bash
BRANCH=$(git branch --show-current | grep '^release/')
gh pr merge "${BRANCH:?}" --merge
```

続けて `main` にタグを打ちます。タグはマージコミットのツリーがブランチと同じときにだけ打たれます。`git diff` が何も出力しないことがその確認です。

```bash
git switch main && git pull --ff-only &&
  git diff --stat --exit-code HEAD^2 HEAD &&
  TAG=v$(scripts/release-version.sh) &&
  git tag -a "$TAG" -m "$TAG" && git push origin "$TAG"
```

### 5. Release のビルド

`main` 上のタグからワークフローを実行します。すべての zip と `SHA256SUMS`、自動生成のリリースノートを持つ**下書き**の Release が作られます。まだ何も公開されていません。手順 3 と同じく、署名の Secret が欠けていれば実行は失敗します。

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
RUN=$(gh workflow run release.yml --ref "${TAG:?}" -f upload_release=true | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

タグは受け渡されません。`build-release.sh` が `GITHUB_REF_NAME`（ローカルでは `HEAD` のタグ）を読み、各アーカイブの `VERSION` に刻みます。Release がすでにあるタグでは、下書きでも公開済みでも、その Release に触れません。run はビルドして notice を出すだけなので、もう一度実行するときは先に下書きを消します（[リリースの取り消し](#リリースの取り消し)）。`-f upload_release=false` を付けると、タグからの実行でもビルドだけを行い、成果物を run に残します。

### 6. 公開

**この手順は人が行います。** リリースノートの中身は判断が要り、公開した Release は取り消せないためです。[Releases](https://github.com/cri-middleware/SpriteStudio-SDK/releases) ページで下書きを開き、`SHA256SUMS` と、それが列挙するファイル（`spritestudio-sdk-*-libs.zip` と `ssconverter-cli-*.zip`）がすべて添付されていることを確かめ、リリースノートを編集し、下書きの印のまま **Publish release** を押します。`scripts/release-channel.sh` が、正式版のタグがすでにあれば pre-release にし、なければ Latest になるようにしてあります。サイトをデプロイするのは Latest になる Release だけです。

公開すると `pages.yml` が動き、[ドキュメントサイト](https://cri-middleware.github.io/SpriteStudio-SDK/) をデプロイします。run を最後まで見届けてから、サイトを開いて確かめます。run は Release の公開から数秒遅れて出るので、ブロックは最大 1 分待ちます。run が失敗しても Release は公開されたままで、サイトは元のまま残ります。原因を直したら、ブロックが見届けた run を `gh run rerun <run-id>` で再実行します。再実行は同じタグをビルドします。

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do
  RUN=$(gh run list -w pages.yml -b "${TAG:?}" -L 1 --json databaseId -q '.[0].databaseId')
  [ -n "$RUN" ] && break
  sleep 5
done
gh run watch "${RUN:?}" --exit-status
```

### 7. クレートの公開

**この手順は人が行います。** crates.io に出したバージョンは取り消せないためです（同じ番号は二度と使えません）。リリースワークフローを、タグから `publish_crates` を付けて実行します。この run はどのプラットフォームもビルドせず、ワークスペースのクレートのうち `publish = false` の付いていないものをすべて、依存先を先にして公開します。タグの Release が公開されていなければ、何も上げる前に失敗します。

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
RUN=$(gh workflow run release.yml --ref "${TAG:?}" -f publish_crates=true | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

トークンはどこにも保存しません。各クレートがこのワークフローを Trusted Publisher に登録しているので、crates.io が 30 分で切れるトークンを run に渡します。登録はクレートごとに一度だけ、そのクレートの owner が crates.io の Settings → Trusted Publishing で行います。値は Repository owner が `cri-middleware`、Repository name が `SpriteStudio-SDK`、Workflow filename が `release.yml` で、Environment は空です。登録の無いクレートがあると run は失敗します。

途中で止まった run が上げたものは、公開されたまま残ります。原因を直してからブロックをもう一度実行すると、すでにあるクレートは飛ばします。

crates.io にまだ無いクレートには Trusted Publisher を登録できません。最初のバージョンだけは、上のブロックの前に、人がスコープ `publish-new` を持つ自分の crates.io のトークンで、タグから `cargo publish -p <crate> --locked` を実行して公開します。公開した人がただ 1 人の owner になります。その直後に Trusted Publisher を登録し、スコープ `change-owners` のトークンで、チームを下のブロックで owner に足します（チームのメンバーしか実行できません）。もう 1 人、人も `cargo owner --add` とその人の crates.io のログイン名で足します。チームは publish と yank はできても owner は変えられず、crates.io は owner に人が 1 人もいない状態を許さないためです。

```bash
CRATE=<crate>
read -rs CARGO_REGISTRY_TOKEN && export CARGO_REGISTRY_TOKEN="${CARGO_REGISTRY_TOKEN:?}" &&   # トークンを貼り付ける
  cargo owner --add github:cri-middleware:spritestudio "${CRATE:?}"
```

### 8. develop へ戻す

`main` を `develop` へマージします。パッチリリースの後は、`develop` が先へ進んだ箇所で衝突します。`develop` のバージョンと `Unreleased` の見出しを残し、パッチの節をその下に置いてください。ブロックは切り離した `origin/develop` の上でマージするので、ほかのチェックアウトがどのブランチにあっても worktree で実行できます。衝突したらそこで止まります。解決して `git commit` し、ブロックの 2 つの `git push` を実行してください。次のバージョンが決まったら、手順 2 と同じやり方で `develop` に `## [X.Y.Z] - Unreleased` の見出しを立てます。

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
git switch --detach origin/develop &&
  git merge --no-ff -m "Merge branch 'main' into develop" origin/main &&
  git push origin HEAD:develop &&
  git push origin --delete "release/$(echo "${TAG:?}" | sed 's/^v//' | cut -d. -f1,2)"
```

プルリクエストのページのボタンでリリースブランチを消してあれば、最後の行は「ブランチが無い」と出るだけです。同じ系統の次のリリースは手順 1 で切り直すので、この後ブランチが要ることはありません。

## 古い系統へのパッチ

修正は最新のリリースにだけ出します（SECURITY.md）。依頼を受けて古い系統を直すとき（7.1.0 の後の 7.0.2 など）は、`main` と `develop` が新しい系統を持っているので、上の手順と 4 か所が違います。下のブロックはリリースブランチで実行します。

1. **手順 1〜3 を、プルリクエストなしで。** 手順 1 のパッチのブロックで、その系統の最新のタグから `release/X.Y` を切ります。修正をコミットするか cherry-pick し、手順 2 のとおりにバージョンを設定して CHANGELOG の節に日付を入れ、手順 3 を `gh pr create` を除いて実行します。この系統のものは `main` に入れません。
2. **タグはブランチに打つ。** 手順 3 の run が通ったら、最初のブロックで `release/X.Y` の先頭にタグを打ちます。
3. **ビルドして、古い系統として公開する。** `scripts/release-channel.sh` がこのリリースを `old` と判定します。下書きは pre-release にならず、自動生成のノートはその系統の 1 つ前の正式版から比べ、`pages.yml` は何もデプロイしません。公開は Releases ページではなく 3 つ目のブロックで行います。ページの既定のままだと Latest になるためです。続く 4 つ目のブロックは、ブランチを離れる前に実行します。手順 7 と同じようにクレートを、ブランチ上のタグから公開します。crates.io の既定のバージョンは新しい系統のままです。
4. **develop へは戻さない。** `develop` にも要る修正なら cherry-pick します。3 つ目のブロックが `release/X.Y` を消します。

```bash
BRANCH=$(git branch --show-current | grep '^release/')
git pull --ff-only origin "${BRANCH:?}" &&
  TAG=v$(scripts/release-version.sh) &&
  git tag -a "$TAG" -m "$TAG" && git push origin "$TAG"
```

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' HEAD)
RUN=$(gh workflow run release.yml --ref "${TAG:?}" -f upload_release=true | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' HEAD)
BRANCH=$(git branch --show-current | grep '^release/')
gh release edit "${TAG:?}" --draft=false --latest=false &&
  git push origin --delete "${BRANCH:?}"
```

```bash
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' HEAD)   # ブランチの先頭が載っているタグ
RUN=$(gh workflow run release.yml --ref "${TAG:?}" -f publish_crates=true | sed 's|.*/||')
gh run watch "${RUN:?}" --exit-status
```

## リリースの取り消し

Release を公開するまでは取り消せます。run が下書きを作っていれば、先にそれを消します。

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
gh release delete "${TAG:?}" --yes
```

一時的な理由で失敗した run は、そのあと手順 5 のブロックで同じタグからもう一度実行します。新しいコミットが要る不具合なら、タグも GitHub と手元の両方から取り下げ、ブランチで直して（消していたらプルリクエストのページから復元して）手順 3 に戻ります。

```bash
git fetch origin --tags
TAG=$(git describe --exact-match --tags --match 'v[0-9]*' origin/main)
git push origin ":refs/tags/${TAG:?}" && git tag -d "${TAG:?}"
```

**公開した後のタグとアセットは恒久的です。** 6 つの Player がそのタグで取得するので、修正は新しいパッチバージョンで出します。クレートも同じで、crates.io はバージョンを差し替えも削除もしません。できるのは yank だけです。スコープ `yank` のトークンで `cargo yank --version <version> <crate>` を実行すると、新しい lockfile はそのバージョンを選ばなくなり、すでに選んでいる lockfile はそのまま使えます。

## パッケージングの再実行

`scripts/build-release.sh` はパッケージング専用で、ビルドは一切行いません。run の成果物を数秒で流し直せます。ワークフローは成果物を 7 日間保持するので、対象は直近 1 週間の run です。`<run-id>` はその run の ID です。スクリプトは `VERSION` に刻むタグをチェックアウトから読むので、ブロックは先にその run がビルドしたコミットをチェックアウトします。

```bash
RUN=<run-id>
git checkout "$(gh run view "${RUN:?}" --json headSha -q .headSha)" &&
  gh run download "${RUN:?}" -D artifacts &&
  scripts/build-release.sh
```

既定の `verify=yes` は、出来上がった zip を開き直して、過去に実際にリリースを壊したものを確認します — 空のアーカイブ、各 Player の `download-sdk.sh` が辿るルートレイアウトの欠落、zip が実体化してしまった macOS `libssruntime.framework` のバージョン symlink、対象を取り違えた `SHA256SUMS`。
