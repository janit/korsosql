# KorsoSQL terms

All the SQL terms KorsoSQL needs for full coverage, checked against the
KorsoSQL 2.0 draft. A term is **set** when the specification gives it a
Korso word and **missing** when it has none yet. **Korso only** marks
words with no SQL equivalent.

The SQL terms come from the 151 keywords of the Turso SQL parser and the
built-in functions of the SQLite dialect.

## Rules to avoid clashes

1. **Check the table "Korso words already taken" below** before picking a
   word. A word can only be reused where the grammar can never confuse the
   two uses, such as a modifier that only appears straight after `PAA`.
2. **Phrases are matched by grammar position** (specification, section 2).
   Reusing a word inside a new phrase is fine if the new phrase can't
   appear in the same position as the old one.
3. **No accent folding.** `PAA` and `PÄÄ` are different words, and so are
   `lisätty` and `lisatty`.
4. **Common Finnish words force quoting.** A table or column named after a
   keyword must be quoted. Prefer words people are unlikely to use as
   names. `NUMERO` and `PÄIVÄ` are already like this.
5. **A word that can end an expression must not start one.** For example,
   a new keyword must not also be a function name.

## Korso words already taken

| Korso | Means | Where |
|---|---|---|
| `AIKALEIMA` | TIMESTAMP | type |
| `AINA YKS LISÄÄ` | integer identity column | column constraint |
| `AINASKI`, `ON NIINKU AINASKI` | `>=` | comparison |
| `AINOO LAATUAAN` | UNIQUE | column constraint |
| `ALAS` | DESC | sorting |
| `DUUNAA` | CREATE | statement |
| `EI AINASKAA`, `EI AINASKAA ENEMPÄÄ KU` | `<=` | comparison |
| `EI KYL` | NOT | expression |
| `EI NIINKU OO` | `<>` | comparison |
| `EI OO MIKÄÄ NÄIST` | NOT IN | expression |
| `EI OO MITÄÄ` | IS NULL | expression |
| `EIKU` | ROLLBACK | transaction |
| `EIKU TAKAS TOHO` | ROLLBACK TO SAVEPOINT | transaction |
| `EMT` | NULL | literal |
| `ENEMMÄ KU` | `>` | comparison |
| `FIKSAA()` | slang spelling fix | function |
| `HEIVAA TAULU ... VITTUUN` | DROP TABLE | statement |
| `HOMMA SELVÄ` | END of `KATO`, `JOS` and `YRITÄ` | expression, control flow |
| `HUUDA()` | UPPER | function |
| `IHAN OIKEESTI` | EXPLAIN ANALYZE | after `SELITÄ NY` |
| `IHANSAMA()` | random number in [0, 1) | function |
| `ISOIN()` | MAX | function |
| `JA NIINKO JÄRJESTYKSES` | ORDER BY | query |
| `JA NÄYTÄ VIEL` | RETURNING | INSERT, UPDATE, DELETE |
| `JA SIT VIEL`, `JA SIT VIEL KAIKKI` | UNION, UNION ALL | query |
| `JA TIETSÄ` | AND, also separates the BETWEEN bounds | expression |
| `JOO` | TRUE | literal |
| `JOO TAI EI` | BOOLEAN | type |
| `JOS` | WHEN branch in `KATO`; procedural IF | expression, control flow |
| `JOS EI VIEL OO` | IF NOT EXISTS | CREATE |
| `JOS KUSEE` | error handler | `YRITÄ` block |
| `JOS LÖYTYY` | IF EXISTS | DROP |
| `JOTAI SINNEPÄI` | FLOAT | type |
| `KAIKKI KAIKKIEN KANS` | CROSS JOIN | query |
| `KANTA` | database | `DUUNAA KANTA` |
| `KATO` | CASE | expression |
| `KATO ET` | CHECK | column constraint |
| `KELPAA()` | COALESCE | function |
| `KORJAA` | ALTER TABLE | statement |
| `KUINKAPITKÄ()` | CHAR_LENGTH | function |
| `KUISKAA()` | LOWER | function |
| `LAINATTU AVAIN` | FOREIGN KEY | table constraint |
| `LIIMAA()` | CONCAT | function |
| `LÄPPÄ(n)` | VARCHAR(n) | type |
| `LÖYTYY` | EXISTS | expression |
| `MAISEMA` | VIEW | `DUUNAA MAISEMA` |
| `MONTAKS()` | COUNT | function |
| `MUISTA TÄÄ` | SAVEPOINT | transaction |
| `MUT VAA` | LIMIT | query, UPDATE, DELETE |
| `MUT VAA NE PORUKAT JOIL` | HAVING | query |
| `MUUTE` | ELSE | expression, control flow |
| `MÖNTTI` | BLOB | type |
| `NII` | THEN | expression, control flow |
| `NIINKU`, `NIINKO`, `NIINKUN` | DISTINCT after `VALKKAA`; AS; part of many phrases | everywhere |
| `NIINKU VITTU` | case-sensitive DISTINCT | query |
| `NUMERO` | INTEGER | type |
| `NY` | modifier after `PAA`, `VIE`, `KORJAA`; part of `NY LÄHTEE`, `SELITÄ NY` | statement |
| `NY LÄHTEE` | BEGIN | transaction |
| `NYT()` | CURRENT_TIMESTAMP | function |
| `NÄÄ VITUN` | VALUES | INSERT |
| `OHO` | notice | control flow |
| `OIKOTIE` | INDEX | `DUUNAA OIKOTIE` |
| `ON JOKU NÄIST` | IN | expression |
| `ON JOSSAI VÄLIL` | BETWEEN | expression |
| `ON JOTAI` | IS NOT NULL | expression |
| `ON NIINKU` | `=` | comparison |
| `ON VÄHÄ NIINKU`, `VÄHÄ` | LIKE | comparison |
| `OTTAA MESSIIN`, `OTTAA VAAN TUTUT MESSIIN` | INNER JOIN | query |
| `OTTAA VASEMMALT KAIKKI MESSIIN` | LEFT JOIN | query |
| `OTTAA OIKEELT KAIKKI MESSIIN` | RIGHT JOIN | query |
| `OTTAA IHAN KAIKKI MESSIIN` | FULL OUTER JOIN | query |
| `PAA` | INSERT INTO | statement |
| `PAKKO OLLA` | NOT NULL | column constraint |
| `PALJONKS()` | SUM | function |
| `PERKELE` | raise an error | control flow |
| `PIENIN()` | MIN | function |
| `PILKKUNUMERO(p,s)` | DECIMAL(p,s) | type |
| `PISKUNEN NUMERO` | SMALLINT | type |
| `PISTÄ` | SET | UPDATE |
| `PISTÄ PORUKOIHIN` | GROUP BY | query |
| `PYÖRISTÄ()` | ROUND | function |
| `PÄIVÄ` | DATE | type |
| `PÄTKÄ()` | SUBSTRING | function |
| `PÄÄAVAIN` | PRIMARY KEY | column constraint |
| `RISTI UUSIX ... NIINKU` | RENAME TABLE | statement |
| `SAATANA` | modifier after `KORJAA` | ALTER TABLE |
| `SAATANAN PERKELE` | abort the transaction and end the session | control flow |
| `SAATANAST()`, `SAATANASTI()` | largest 64-bit integer | function |
| `SE ON SIIN` | COMMIT | transaction |
| `SELITÄ NY` | EXPLAIN | statement |
| `SEPOSTUS` | TEXT | type |
| `SIISTI()` | TRIM | function |
| `SILLEE ET` | ON (join condition) | query |
| `SIMOSTI()` | 100 | function |
| `SIT` | modifier after `PAA`; part of `JA SIT VIEL`, `TAI SIT` | statement |
| `SOVITAA ET` | WITH | query |
| `SUUNNILLEE()` | AVG | function |
| `TAI SIT` | OR | expression |
| `TAULU` | TABLE | `DUUNAA`, `HEIVAA`, `VEDÄ` |
| `TEESIIT(x NIINKU type)` | CAST | function |
| `TIETSÄ` | DEFAULT | INSERT values, column constraint |
| `TIETSÄ MISS` | WHERE | query, UPDATE, DELETE |
| `TOHO`, `TOHON` | after column (ALTER); part of `VIITTAA TOHON`, `EIKU TAKAS TOHO` | ALTER TABLE |
| `TOST` | FROM | query, DELETE, `DUUNAA OIKOTIE` |
| `TOTANOIN`, `TOTANOI` | part of `TOTANOIN LAIT NIINKU` | ALTER TABLE |
| `TYHJII()` | 1 if NULL, otherwise 0 | function |
| `TÄHÄ`, `TÄHÄN` | before column | ALTER TABLE |
| `TÄN KAUTTA` | USING | query |
| `UNOHA TÄÄ` | RELEASE SAVEPOINT | transaction |
| `UUSIX` | change a column's type; part of `RISTI UUSIX` | ALTER TABLE |
| `VAIHA` | UPDATE | statement |
| `VALKKAA` | SELECT | statement |
| `VEDÄ TAULU ... TYHJÄX` | TRUNCATE | statement |
| `VIE` | DELETE | statement |
| `VIITTAA TOHON` | REFERENCES | column constraint |
| `VITTU` | after `PAA`: skip bad rows; after `VALKKAA NIINKU`: case matters | INSERT, query |
| `VITTUU` | DROP COLUMN | ALTER TABLE |
| `VITTUUN` | modifier after `VIE`; required last word of `HEIVAA TAULU` | DELETE, DROP |
| `VITUNISO NUMERO` | BIGINT | type |
| `VITUT` | FALSE | literal |
| `VOI VITTU` | warning | control flow |
| `VÄHEMMÄ KU` | `<` | comparison |
| `YLÖS` | ASC | sorting |
| `YRITÄ` | start of a try block | control flow |

## Statements

| SQL | Korso | Status | Description |
|---|---|---|---|
| `SELECT` | `VALKKAA` | set | Read rows. |
| `INSERT INTO` | `PAA` | set | Add rows. |
| `UPDATE ... SET` | `VAIHA ... PISTÄ` | set | Change values in existing rows. |
| `DELETE FROM` | `VIE ... TOST` | set | Remove rows. |
| `ALTER TABLE` | `KORJAA` | set | Change a table's columns. |
| `CREATE TABLE` | `DUUNAA TAULU` | set | Make a table. |
| `CREATE INDEX` | `DUUNAA OIKOTIE name TOST table (cols)` | set | Make an index: a sorted lookup structure that speeds up searches. |
| `CREATE VIEW` | `DUUNAA MAISEMA` | set | A saved query that can be read like a table. |
| `CREATE DATABASE` | `DUUNAA KANTA` | set | Make a database. Not in SQLite (see the review). |
| `DROP TABLE` | `HEIVAA TAULU ... VITTUUN` | set | Delete a table. |
| `TRUNCATE` | `VEDÄ TAULU ... TYHJÄX` | set | Delete every row. Not in SQLite, but works as `DELETE FROM t`. |
| `ALTER TABLE ... RENAME TO` | `RISTI UUSIX ... NIINKU` | set | Rename a table. |
| `EXPLAIN` | `SELITÄ NY` | set | Show how a query runs instead of running it. |
| `EXPLAIN ANALYZE` | `SELITÄ NY IHAN OIKEESTI` | set | Run the query and show real timings. Not in SQLite or Turso. |
| `IF NOT EXISTS` | `JOS EI VIEL OO` | set | No error if the object already exists. |
| `IF EXISTS` | `JOS LÖYTYY` | set | No error if the object doesn't exist. |
| `DROP INDEX` |  | missing | Delete an index. |
| `DROP VIEW` |  | missing | Delete a view. |
| `UNIQUE INDEX` |  | missing | An index that also forbids duplicate values. |
| partial index (`CREATE INDEX ... WHERE`) |  | missing | An index over only the rows that match a condition. |
| `ALTER TABLE ... RENAME COLUMN` |  | missing | Rename a column. |
| `CREATE TRIGGER` / `DROP TRIGGER` |  | missing | Code that runs automatically when rows change. |
| `BEFORE`, `AFTER`, `INSTEAD OF`, `FOR EACH ROW`, `UPDATE OF` |  | missing | When a trigger runs. |
| `RAISE()` |  | missing | Stop inside a trigger with an error. `PERKELE` could cover it. |
| `CREATE MATERIALIZED VIEW` |  | missing | Turso: a view whose result is stored and kept up to date. |
| `CREATE TYPE` / `DROP TYPE` |  | missing | Turso: user-defined column types. |
| `CREATE VIRTUAL TABLE` |  | missing | A table whose rows come from an extension (full-text search, CSV, …). |
| `TEMP`, `TEMPORARY` |  | missing | An object that disappears when the connection closes. |
| `REPLACE INTO` |  | missing | Insert, deleting any existing row with the same key first. |
| `INSERT ... DEFAULT VALUES` |  | missing | Insert one row with every column at its default. |
| `PRAGMA` |  | missing | Read or change a database setting. |
| `ANALYZE` |  | missing | Collect statistics that help pick indexes. |
| `VACUUM` |  | missing | Rebuild the database file to free unused space. |
| `REINDEX` |  | missing | Rebuild indexes. |
| `OPTIMIZE` |  | missing | Turso: optimize an index. |
| `ATTACH DATABASE` / `DETACH DATABASE` |  | missing | Open or close another database file in the same connection. |
| `EXPLAIN QUERY PLAN` |  | missing | Show which indexes a query uses. Shorter output than `SELITÄ NY`. |

## Queries

| SQL | Korso | Status | Description |
|---|---|---|---|
| `DISTINCT` | `NIINKU` / `NIINKU VITTU` | set | Drop duplicate rows. Only right after `VALKKAA`. |
| `DISTINCT` inside an aggregate | | missing | `count(DISTINCT x)`: count each value once. |
| `ALL` | | missing | `SELECT ALL`: keep duplicates (the default). `UNION ALL` is set. |
| `*` | `*` | set | Every column. |
| `AS` | `NIINKU` | set | Another name for a column or table. |
| `FROM` | `TOST` | set | The tables to read from. |
| `WHERE` | `TIETSÄ MISS` | set | Keep only matching rows. |
| `GROUP BY` | `PISTÄ PORUKOIHIN` | set | Put rows with the same values together. |
| `HAVING` | `MUT VAA NE PORUKAT JOIL` | set | Keep only matching groups. |
| `ORDER BY` | `JA NIINKO JÄRJESTYKSES` | set | Sort the result. |
| `ASC`, `DESC` | `YLÖS`, `ALAS` | set | Smallest first, largest first. |
| `NULLS FIRST`, `NULLS LAST` | | missing | Where NULL values go when sorting. |
| `COLLATE` | | missing | Choose how text is compared, for example ignoring case. |
| `LIMIT` | `MUT VAA` | set | At most this many rows. |
| `OFFSET` | `MUT VAA offset, count` | set | Only the comma form. No separate word. |
| `UNION`, `UNION ALL` | `JA SIT VIEL`, `JA SIT VIEL KAIKKI` | set | Combine two queries. |
| `INTERSECT` | | missing | Rows found in both queries. |
| `EXCEPT` | | missing | Rows from the first query that are not in the second. |
| `WITH` | `SOVITAA ET` | set | Named subqueries before the main query. |
| `WITH RECURSIVE` | | missing | A named subquery that refers to itself. The spec says nonrecursive only. |
| `MATERIALIZED` / `NOT MATERIALIZED` | | missing | Whether a WITH subquery is computed once. |
| `RETURNING` | `JA NÄYTÄ VIEL` | set | INSERT/UPDATE/DELETE also returns the changed rows. |
| `INDEXED BY`, `NOT INDEXED` | | missing | Force or forbid an index. |
| `VALUES` | `NÄÄ VITUN` | set | Rows written out by hand. |
| `DEFAULT` | `TIETSÄ` | set | The column's default value. |

## Joins

| SQL | Korso | Status | Description |
|---|---|---|---|
| `JOIN`, `INNER JOIN` | `OTTAA MESSIIN`, `OTTAA VAAN TUTUT MESSIIN` | set | Rows that match in both tables. |
| `LEFT JOIN` | `OTTAA VASEMMALT KAIKKI MESSIIN` | set | All rows of the left table. |
| `RIGHT JOIN` | `OTTAA OIKEELT KAIKKI MESSIIN` | set | All rows of the right table. |
| `FULL OUTER JOIN` | `OTTAA IHAN KAIKKI MESSIIN` | set | All rows of both tables. |
| `CROSS JOIN` | `KAIKKI KAIKKIEN KANS` | set | Every row of one table with every row of the other. |
| `ON` | `SILLEE ET` | set | The join condition. |
| `USING` | `TÄN KAUTTA` | set | Join on columns with the same name. |
| `NATURAL JOIN` | | missing | Join on every column name the tables share. |

## Conditions and operators

| SQL | Korso | Status | Description |
|---|---|---|---|
| `=` | `ON NIINKU` | set | Equal. |
| `<>` | `EI NIINKU OO` | set | Not equal. |
| `>`, `<` | `ENEMMÄ KU`, `VÄHEMMÄ KU` | set | Greater than, less than. |
| `>=`, `<=` | `AINASKI`, `EI AINASKAA` | set | At least, at most. |
| `AND` | `JA TIETSÄ` | set | Both are true. |
| `OR` | `TAI SIT` | set | At least one is true. |
| `NOT` | `EI KYL` | set | Turns true into false. |
| `IS NULL`, `IS NOT NULL` | `EI OO MITÄÄ`, `ON JOTAI` | set | Has no value, has a value. |
| `IS`, `IS NOT` (general) | | missing | Equal, treating NULL as a value: `a IS b`. |
| `IS DISTINCT FROM` | | missing | Same as `IS NOT`. |
| `IN`, `NOT IN` | `ON JOKU NÄIST`, `EI OO MIKÄÄ NÄIST` | set | One of a list or a subquery. |
| `BETWEEN` | `ON JOSSAI VÄLIL a JA TIETSÄ b` | set | In a range, ends included. |
| `NOT BETWEEN` | | missing | Outside a range. `EI KYL (x ON JOSSAI VÄLIL …)` works meanwhile. |
| `EXISTS` | `LÖYTYY (query)` | set | The subquery returns a row. |
| `LIKE` | `VÄHÄ`, `ON VÄHÄ NIINKU` | set | Matches a pattern with `%` and `_`. |
| `NOT LIKE` | | missing | Doesn't match the pattern. |
| `ESCAPE` | | missing | In LIKE, the character that makes `%` or `_` mean itself. |
| `GLOB` | | missing | Unix-style pattern with `*` and `?`, case matters. |
| `REGEXP` | | missing | Regular expression match. |
| `MATCH` | | missing | Full-text search match. |
| `CASE WHEN ... THEN ... ELSE ... END` | `KATO JOS ... NII ... MUUTE ... HOMMA SELVÄ` | set | Pick a value by condition. |
| `CASE x WHEN v THEN ...` | | missing | Short form: compare one value against several. |
| `CAST(x AS t)` | `TEESIIT(x NIINKU t)` | set | Convert a value to another type. |
| `\|\|` | `LIIMAA()` | set | Join texts (as a function). |
| `+ - * / %`, `& \| ~ << >>`, `->`, `->>` | symbols | set | Symbols stay as they are. |

## Literals

| SQL | Korso | Status | Description |
|---|---|---|---|
| `TRUE`, `FALSE`, `NULL` | `JOO`, `VITUT`, `EMT` | set | |
| `CURRENT_TIMESTAMP` | `NYT()` | set | Current date and time. |
| `CURRENT_DATE` | | missing | Today's date. |
| `CURRENT_TIME` | | missing | Current time. |

## Types

| SQL | Korso | Status | Description |
|---|---|---|---|
| `SMALLINT`, `INTEGER`, `BIGINT` | `PISKUNEN NUMERO`, `NUMERO`, `VITUNISO NUMERO` | set | Whole numbers. |
| `FLOAT`, `DECIMAL(p,s)` | `JOTAI SINNEPÄI`, `PILKKUNUMERO(p,s)` | set | Decimal numbers. |
| `BOOLEAN` | `JOO TAI EI` | set | True or false. |
| `VARCHAR(n)`, `TEXT`, `BLOB` | `LÄPPÄ(n)`, `SEPOSTUS`, `MÖNTTI` | set | Text and raw bytes. |
| `DATE`, `TIMESTAMP` | `PÄIVÄ`, `AIKALEIMA` | set | Date, date and time. |
| `TIME` | | missing | Time of day. |
| `REAL` | | missing | SQLite's own name for a decimal number. Native names are allowed, so optional. |

## Column and table definitions

| SQL | Korso | Status | Description |
|---|---|---|---|
| `PRIMARY KEY` | `PÄÄAVAIN` | set | Identifies each row. |
| `NOT NULL` | `PAKKO OLLA` | set | Must have a value. |
| `UNIQUE` | `AINOO LAATUAAN` | set | No duplicates. |
| `DEFAULT` | `TIETSÄ` | set | Value used when none is given. |
| `CHECK` | `KATO ET (...)` | set | A condition every row must meet. |
| `REFERENCES` | `VIITTAA TOHON` | set | The value must exist in another table. |
| `FOREIGN KEY` (table level) | `LAINATTU AVAIN` | set | Same, for several columns. |
| identity / `AUTOINCREMENT` | `AINA YKS LISÄÄ` | set | Numbers new rows automatically. |
| table-level `PRIMARY KEY (a, b)` | | missing | A key made of several columns. |
| table-level `UNIQUE (a, b)` | | missing | No duplicate combinations. |
| table-level `CHECK` | | missing | A condition over several columns. |
| `CONSTRAINT name` | | missing | Gives a rule a name. |
| `ON DELETE` / `ON UPDATE` | | missing | What happens to child rows when the parent changes. |
| `CASCADE`, `RESTRICT`, `SET NULL`, `SET DEFAULT`, `NO ACTION` | | missing | The possible actions. |
| `DEFERRABLE INITIALLY DEFERRED` | | missing | Check the foreign key at commit, not right away. |
| `COLLATE` (column) | | missing | Default text comparison for the column. |
| `GENERATED ALWAYS AS` | | missing | A column computed from other columns. |
| `WITHOUT ROWID` | | missing | A table stored by its primary key. |

## Conflict handling

| SQL | Korso | Status | Description |
|---|---|---|---|
| `INSERT OR IGNORE` | `PAA VITTU` | set | Skip rows that break a rule. The spec also asks for a warning per row. |
| `ON CONFLICT DO NOTHING` | | missing | Upsert: skip the row on a conflict. |
| `ON CONFLICT DO UPDATE SET` | | missing | Upsert: update the existing row instead. |
| `OR REPLACE`, `OR ABORT`, `OR FAIL`, `OR ROLLBACK` | | missing | Other ways to handle a conflict. |

## Transactions

| SQL | Korso | Status | Description |
|---|---|---|---|
| `BEGIN` | `NY LÄHTEE` | set | Start a transaction. |
| `COMMIT` | `SE ON SIIN` | set | Save it. |
| `ROLLBACK` | `EIKU` | set | Undo it. |
| `SAVEPOINT` | `MUISTA TÄÄ` | set | A point you can undo back to. |
| `ROLLBACK TO` | `EIKU TAKAS TOHO` | set | Undo back to a savepoint. |
| `RELEASE` | `UNOHA TÄÄ` | set | Forget a savepoint, keeping its changes. |
| `BEGIN DEFERRED / IMMEDIATE / EXCLUSIVE` | | missing | When the write lock is taken. |
| `BEGIN CONCURRENT` | | missing | Turso: transactions that write at the same time (MVCC). |

## Window functions

All missing. Turso supports the basic ones: `row_number`, `rank`,
`dense_rank`, `first_value`, `last_value`, `nth_value` and aggregates with
`OVER`.

| SQL | Description |
|---|---|
| `OVER (...)` | Run a function over the rows near the current row, without grouping. |
| `PARTITION BY` | Split the rows into separate sets. |
| `WINDOW name AS (...)` | A named window definition. |
| `FILTER (WHERE ...)` | An aggregate only counts matching rows. |
| `ROWS`, `RANGE`, `GROUPS`, `UNBOUNDED`, `PRECEDING`, `FOLLOWING`, `CURRENT ROW`, `EXCLUDE` | Window size. Not supported by Turso yet. |
| `WITHIN GROUP (ORDER BY ...)` | The order an aggregate reads its rows in. |
| `row_number()`, `rank()`, `dense_rank()` | Row position in the window. |
| `first_value()`, `last_value()`, `nth_value()` | Value from a given row of the window. |
| `lag()`, `lead()`, `ntile()`, `percent_rank()`, `cume_dist()` | Not supported by Turso yet. |

## Functions

### Set

| SQL | Korso |
|---|---|
| `count` | `MONTAKS` |
| `sum`, `avg` | `PALJONKS`, `SUUNNILLEE` |
| `min`, `max` | `PIENIN`, `ISOIN` |
| `round` | `PYÖRISTÄ` |
| random number | `IHANSAMA` |
| `CURRENT_TIMESTAMP` | `NYT` |
| `length` / `char_length` | `KUINKAPITKÄ` |
| `upper`, `lower` | `HUUDA`, `KUISKAA` |
| `concat` | `LIIMAA` |
| `substr` / `substring` | `PÄTKÄ` |
| `trim` | `SIISTI` |
| `coalesce` | `KELPAA` |
| `CAST` | `TEESIIT` |
| (Korso only) | `SAATANAST`, `SIMOSTI`, `TYHJII`, `FIKSAA` |

### Missing

| SQL | Description |
|---|---|
| `total(x)` | Sum as a decimal number, 0.0 when there are no rows. |
| `group_concat(x, sep)`, `string_agg` | Join the values of many rows into one text. |
| `ltrim`, `rtrim` | Remove spaces from one end. |
| `replace(t, a, b)` | Replace every `a` with `b`. |
| `instr(t, part)` | Position of `part` in the text. |
| `concat_ws(sep, ...)` | Join texts with a separator. |
| `printf` / `format` | Formatted text. |
| `quote`, `hex`, `unhex`, `char`, `unicode` | Convert between values, text and codes. |
| `lpad`, `rpad`, `repeat`, `reverse` | Pad, repeat or reverse text. |
| `abs`, `sign`, `ceil`, `floor`, `trunc` | Number helpers. |
| `sqrt`, `pow`, `exp`, `ln`, `log`, `mod`, `pi` | Math. |
| `ifnull(a, b)`, `nullif(a, b)`, `iif(c, a, b)` | NULL and condition helpers. |
| `date`, `time`, `datetime`, `strftime`, `julianday`, `unixepoch`, `timediff` | Dates and times. |
| `typeof(x)` | The value's type. |
| `last_insert_rowid()`, `changes()`, `total_changes()` | Information about the last change. |
| `randomblob(n)`, `zeroblob(n)` | Random or zero bytes. |

Function families that can stay in English: `json_*` (28), `vector*` (13),
`array*` (18), `fts_*` (3), and trigonometry.
