# Slipdock

Slipdock takes a MySQL database out of one server and puts it into another with mydumper and myloader, from a command line tool or a desktop app.

## Language

**Profile**:
A named MySQL server connection the user keeps, with the settings Slipdock uses for it.
_Avoid_: connection, server, account

**Dump**:
A folder of a database's tables taken from the server of a **Profile**, named `<database>__<profile>__<time>`.
_Avoid_: backup, export, snapshot

**Dump name**:
The folder name of a **Dump**, which tells its database, its **Profile** (missing in older dumps) and when it was taken.

**Load**:
Putting a **Dump** into a target database, which drops and recreates the tables it holds.
_Avoid_: restore, import

**Tool**:
One of the outside programs Slipdock drives: mydumper, myloader, mysql or zstd.

**Plan**:
A **Dump** or **Load** that has been checked but not started, with the summary the user confirms.

**Run**:
One **Tool** working on a **Plan**, from start to its **Outcome**.
_Avoid_: job, task, process

**Run state**:
What the **Tool**'s log has told so far about a **Run**: stage, tables and problems.
_Avoid_: progress (that is one tick of it)

**Outcome**:
How a **Run** ended: exit code, whether it was interrupted, what the **Tool** printed, and the final **Run state**.

**Interrupted**:
A **Run** the user cancelled (Ctrl-C or Cancel) before it ended on its own, whatever the **Tool** did after that.

**Report**:
The lines Slipdock shows the user about a **Plan** or an **Outcome**, the same in the app and on the command line.

**Notice**:
The desktop notification sent when a **Run** ends.
