Conflicts are modify/delete on ada/obj build output. Head deleted them and ignores /ada/obj/ in .gitignore.
Resolution: keep deletion; removed ada/obj from the index (git rm --cached). No source file changed on the other side in these paths.
Also untracked the other side's new ada/obj artifacts (same ignored directory).
