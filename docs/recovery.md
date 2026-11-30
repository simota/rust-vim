# Recovering interrupted saves

M1 implemented save backup recovery to protect original data from forced termination during a save. M4 restores unsaved edits to the buffer from a separate journal.

A direct write modifies the original inode to preserve links. Forced termination can leave partial data at the destination, but all pre-change bytes are kept in the independent, synced file `original`. At startup, the editor loads the complete detected pre-save data into the buffer without opening partial data as normal text. Use `:recover` to explicitly restore to the same inode. Before recovery, `:w!` and regular `:q` are rejected, and `:q!` exits leaving the backup. Writing to another name is allowed.

Edits made before recovery stay in the buffer. `:recover` restores the pre-save raw bytes without marking the current edits saved. Encoding round-trip warnings are also retained. An actual PTY test verified editing after recovery and saving with `:wq`.

## Records and sync order

Store the following in a mode 0700 `.rust-vim-backup-*` directory. If it cannot be created in the destination parent, use the system temporary directory (including TMPDIR).

| File | Contents |
| --- | --- |
| original | Independent copy of all pre-save bytes |
| target | Resolved absolute path of the destination, as raw Linux bytes |
| lock | Exclusive lock during save/recovery, released on process exit |
| ready | Record of a synced backup |
| restore-mode | Original mode when explicit recovery temporarily adds write permission to an owned file |
| save-mode | Record of temporarily granting the owner read or write permission while preparing an append |

ready contains magic `RVBACK01` and little endian u64 device, inode, length, and FNV-1a 64 bit checksum. The checksum detects corruption and provides no cryptographic authentication.

After fsync of original, target, backup directory, and parent, recheck the pre-save mtime, size, and inode before writing ready to a temporary file. Fsync and rename ready, then sync the backup directory. Only then truncate the original file. A partial ready write is never exposed as a valid record.

After write/recovery completes and the destination is fsynced, remove ready first and sync the directory. Then remove the rest of the backup and sync the parent. If forcibly terminated during cleanup, the complete destination already exists and a partly removed original is never read as recovery input.

## Detection and races

Scan the destination parent and current system temporary directory. Inspect only directories with the same owner and mode 0700, and verify regular file type and inode on the open handle too. Resolve symlinks to their targets and match hard-link aliases within the detection scope by inode. Changing TMPDIR or opening only through a hard-link name in a different directory does not trigger an exhaustive search outside the original detection scope. Retain a record of the save path and temporary directory used.

Use the lock to identify backups in use and return an error instead of reading a partial destination. Never select automatically among multiple candidates. On recovery, revalidate original length and checksum and the destination inode, and compare mtime and size observed at startup. Reject external changes after startup, inode replacement, or corrupt backups without overwriting.

If direct append fails, use the count of successfully written bytes, including short writes, to check current length and appended bytes before truncating back. If length, appended range, or metadata changes externally during verification, retain the current destination and synced backup and report the backup location. The lock is advisory. Writers that ignore it can still change the file between final verification and truncation.

Recovery writes in 64 KiB chunks. Intermediate errors and forced termination leave original and ready intact. Reopen after failure to observe the current destination state and retry recovery. Cleanup errors after commit can leave the destination already restored, so the return value alone does not establish that recovery failed.

To explicitly recover without owner write permission, verify the pending backup and destination inode, sync the original mode to `restore-mode` as little endian u32, then temporarily add the owner's write bit. Open a writable FD on the same inode, sync the restored mode, remove the record, and restore content. If the record remains, the next explicit recovery can resume when current permissions match the recorded or temporary mode.

To obtain an FD before append, sync `target`, `lock`, and `save-mode` in a dedicated directory separate from the content backup before adding temporary permission. Record magic `RVSAVE01`, little endian u64 device and inode, and little endian u32 original mode and bits to add. Sync the restored mode and remove this record before regular backup and append. On reopening an interrupted file, verify the same owner and inode, and restore the original mode and remove the record if permissions match the original or temporary mode. Keep destination content intact. Retain and report the record if external permission changes or a different inode are detected.

If only legacy original/target remain, report the original data location and avoid automatic application because integrity and inode cannot be guaranteed. Retain all existing data and backups.

## Fault injection evidence

Confirm that the child reached the relevant stage before sending SIGKILL at each of 6 regular atomic save stages, 10 direct-write stages (including error recovery), and 5 explicit recovery stages. Keep existing tests for complete old/new atomic destinations and partial direct-write destinations. Verify the following as well.

- Before destructive direct writing, the original path is complete. After destruction, original matches every original byte, and loading retrieves that complete content.
- After explicit recovery, the original path and hard links match every original byte. Regular reads and append preparation permission recovery preserve content. The inode stays the same.
- Forced termination during recovery leaves original complete, and recovery can finish after reopening.
- Forced termination after commit loads the complete destination and leaves cleanup records unapplied.
- Regular direct-write errors restore the original path. A missing recovery source, conflict, or corruption is rejected and retained.

Verify the unwritable-directory path as a real unprivileged UID. Even in a root Docker container, run the same test as UID/GID 65534 without skipping. Also verify startup detection, q rejection, recover, editing, wq, CRLF preservation, and termios restoration in an actual PTY.

## Recovering unsaved edits

At startup, read the target and offer `:recover` if a remaining edit journal matches both the path and the loaded text. For unnamed buffers, launch without arguments to check for a match. The original file opens as usual, and `:recover` adds the result to the buffer as unsaved edits. Undo with `u`. Save to disk with `:write`.

Append journal entries in a directory under the system temporary directory (including `TMPDIR`) accessible only to the effective user. Each record contains the pre-edit version and text checksum, changes in application order, and the post-edit position. The worker syncs records, each with a length and checksum. Exclude records locked by other processes from recovery candidates. For an incomplete final record, use entries through the last valid record. Retain journals with mismatched text.

When startup configuration `:read` or substitution uses the same path as target loading, begin recording with the startup command using the text just loaded from disk as the baseline. In a new session, open the target with the same configuration or `-u NONE` and run `:recover`. Preserve current edits if text, revision, or path changed since the recovery prompt.

After saving the entire buffer to the same file, the next edit creates a new journal. Normal exit deletes journals created in that session. On recovery, sync the new journal before deleting the old record. If there is an interrupted-write backup, restore it first with `:recover`.

This format is specific to rust-vim. To compare with Vim 8.2, open the same file in both, forcibly terminate the process after `iX<Esc>`, and open the same file again. rust-vim offers `:recover`, while Vim displays a swap file warning. The format and recovery prompts differ by design.
