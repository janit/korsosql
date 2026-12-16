# KorsoSQL 2.0

**Draft dialect specification · 16 December 2026 · UTF-8**

KorsoSQL lets you write SQL in colloquial Finnish. A query can be as short as

```sql
VALKKAA 'Moro maailma' NIINKU tervehdys;
```

This draft builds on the [original KorsoSQL page](https://janit.iki.fi/shit/korsosql.html). The original defines the four statement families `VALKKAA`, `PAA`, `VIE` and `KORJAA`, several predicates and four functions. The remaining syntax, precise execution rules and compatibility choices below are proposals for 2.0. This document describes a language, without assuming a particular database engine.

## 1. A working example

Run these statements in order on an empty database. The result contains one row, with `nimi` equal to `Häkkinen` and `yhteensä` equal to `25`.

```sql
DUUNAA TAULU käyttäjät (
    tunnus NUMERO PÄÄAVAIN,
    nimi LÄPPÄ(100) PAKKO OLLA,
    sähköposti LÄPPÄ(255) AINOO LAATUAAN,
    lisätty AIKALEIMA TIETSÄ NYT()
);

DUUNAA TAULU velat (
    tunnus NUMERO PÄÄAVAIN,
    käyttäjä NUMERO PAKKO OLLA VIITTAA TOHON käyttäjät(tunnus),
    määrä PILKKUNUMERO(10, 2) PAKKO OLLA KATO ET (määrä >= 0),
    maksettu JOO TAI EI TIETSÄ VITUT PAKKO OLLA
);

PAA käyttäjät (tunnus, nimi, sähköposti)
NÄÄ VITUN (1, 'Häkkinen', 'häkkinen@example.org'), (2, 'Mäkinen', EMT);

PAA velat (tunnus, käyttäjä, määrä)
NÄÄ VITUN (1, 1, 10), (2, 1, 15), (3, 2, 5);

VALKKAA k.nimi, PALJONKS(v.määrä) NIINKU yhteensä
TOST käyttäjät NIINKU k
OTTAA MESSIIN velat NIINKU v SILLEE ET v.käyttäjä ON NIINKU k.tunnus
TIETSÄ MISS v.maksettu ON NIINKU VITUT
PISTÄ PORUKOIHIN k.tunnus, k.nimi
MUT VAA NE PORUKAT JOIL PALJONKS(v.määrä) AINASKI 25
JA NIINKO JÄRJESTYKSES yhteensä ALAS, k.nimi YLÖS
MUT VAA 10;
```

## 2. Reading and parsing the language

In grammar blocks, square brackets indicate optional syntax, braces indicate repetition, `|` separates alternatives and lowercase names stand for grammar elements. A list contains one or more comma-separated items. Each top-level statement ends with `;`. An interactive client may accept end of input in its place.

- Decode UTF-8 strictly. Match keywords case-insensitively after Unicode NFC normalization. Never strip accents or transliterate. `lisätty` and `lisatty` are different identifiers.
- Unquoted names start with a Unicode letter or underscore and continue with letters, combining marks, digits or underscores. Normalize them to NFC and lowercase. Preserve double-quoted names exactly. Double an internal double quote.
- Single quotes delimit strings. Write `'Äijä''s'` for a string containing an apostrophe. Preserve literal text, including case and whitespace. Numeric literals use a decimal point. Parameter markers follow the target database.
- A line comment starts with `--`. A block comment runs from `/*` to the next `*/`. Comments count as whitespace. Never translate words inside comments, literals or quoted names.
- Match the longest complete phrase allowed at the current grammar position, even across line breaks. For example, recognize the entire `MUT VAA NE PORUKAT JOIL` before trying `MUT VAA`. Quote a name that conflicts with a keyword.
- Accept `NIINKO`, `NIINKU` and `NIINKUN` interchangeably as keyword tokens. Emit the spellings shown in the grammar. No other word may be discarded as filler.
- Bind parameters as values. Pass arithmetic, numeric comparisons, type conversions and SQL three-valued logic through to the target database. An unsupported feature must produce a diagnostic before execution. Never silently omit a modifier.

## 3. Queries

```text
query      ::= [SOVITAA ET binding {, binding}] select {union select}
               [order] [limit]
binding    ::= name NIINKU (query)
union      ::= JA SIT VIEL [KAIKKI]
select     ::= VALKKAA [NIINKU [VITTU]] item {, item}
               [TOST source {join}]
               [TIETSÄ MISS predicate]
               [PISTÄ PORUKOIHIN expression-list]
               [MUT VAA NE PORUKAT JOIL predicate]
item       ::= * | name.* | expression [NIINKU name]
source     ::= table [NIINKU name] | (query) NIINKU name
order      ::= JA NIINKO JÄRJESTYKSES key {, key}
key        ::= expression [YLÖS | ALAS]
limit      ::= MUT VAA [offset,] count
```

`SOVITAA ET` introduces nonrecursive common table expressions. Each binding can refer to earlier bindings. `JA SIT VIEL` combines compatible result sets and removes duplicate rows. Adding `KAIKKI` preserves duplicates. Evaluate unions left to right. Ordering and slicing apply to the combined result.

Immediately after `VALKKAA`, `NIINKU` removes duplicate projected rows using case-insensitive text comparison (NFC followed by Unicode case folding). `NIINKU VITTU` compares text case-sensitively in NFC. In both modes NULLs compare equal for duplicate removal. Return an original representative of each group. Its spelling is unspecified when several spellings match. Elsewhere `NIINKU` can introduce an alias or form part of a predicate.

`TIETSÄ MISS` filters rows before grouping. `PISTÄ PORUKOIHIN` forms groups. `MUT VAA NE PORUKAT JOIL` filters groups after aggregation. `YLÖS` is ascending and is the default. `ALAS` is descending. Offset and count must be nonnegative integers. `MUT VAA 5, 10` skips five rows and returns at most ten. Use a unique final sort key for repeatable paging.

### Joins

```text
join      ::= join-kind source (SILLEE ET predicate | TÄN KAUTTA (name-list))
            | KAIKKI KAIKKIEN KANS source
```

| Phrase | SQL operation |
| --- | --- |
| `OTTAA MESSIIN` or `OTTAA VAAN TUTUT MESSIIN` | INNER JOIN |
| `OTTAA VASEMMALT KAIKKI MESSIIN` | LEFT JOIN |
| `OTTAA OIKEELT KAIKKI MESSIIN` | RIGHT JOIN |
| `OTTAA IHAN KAIKKI MESSIIN` | FULL OUTER JOIN |
| `KAIKKI KAIKKIEN KANS` | CROSS JOIN |
| `SILLEE ET` | ON |
| `TÄN KAUTTA` | USING |

## 4. Expressions

| KorsoSQL | Meaning |
| --- | --- |
| `JOO`, `VITUT`, `EMT` | TRUE, FALSE, NULL |
| `ON NIINKU`, `EI NIINKU OO` | `=`, `<>` |
| `ENEMMÄ KU`, `VÄHEMMÄ KU` | `>`, `<` |
| `AINASKI`, `EI AINASKAA` | `>=`, `<=` |
| `ON NIINKU AINASKI`, `EI AINASKAA ENEMPÄÄ KU` | Longer forms of `>=`, `<=` |
| `VÄHÄ` or `ON VÄHÄ NIINKU` | LIKE, with `%` for any sequence and `_` for one character |
| `EI OO MITÄÄ`, `ON JOTAI` | IS NULL, IS NOT NULL |
| `ON JOKU NÄIST`, `EI OO MIKÄÄ NÄIST` | IN, NOT IN with a parenthesized list or query |
| `x ON JOSSAI VÄLIL a JA TIETSÄ b` | Inclusive BETWEEN |
| `LÖYTYY (query)` | EXISTS |
| `EI KYL`, `JA TIETSÄ`, `TAI SIT` | NOT, AND, OR |

Standard symbolic comparisons remain valid. From tightest to loosest, apply parentheses and calls, unary signs, multiplication and division, addition and subtraction, predicates, NOT, AND, OR. The first `JA TIETSÄ` inside a range separates the bounds. Comparisons do not chain. Equality with `EMT` yields unknown. Only true passes a filter.

A conditional expression evaluates the first matching branch. The fallback defaults to `EMT`.

```sql
VALKKAA määrä,
    KATO
        JOS maksettu NII 'Maksettu'
        JOS määrä AINASKI 100 NII 'Kusessa'
        MUUTE 'Vähän velkaa'
    HOMMA SELVÄ NIINKU tilanne
TOST velat;
```

## 5. Writing rows

```text
insert ::= PAA [VITTU] [SIT | NY] table [(name-list)]
           (NÄÄ VITUN row {, row} | query)
row    ::= (value {, value})
value  ::= expression | TIETSÄ
update ::= VAIHA table PISTÄ assignment {, assignment}
           [TIETSÄ MISS predicate] [order] [limit] [returning]
assignment ::= name = value
delete ::= VIE [NY] [VITTUUN] TOST table
           [TIETSÄ MISS predicate] [order] [limit] [returning]
returning ::= JA NÄYTÄ VIEL item {, item}
```

An insert may also end with `returning`. Match values to columns by position. `TIETSÄ` requests the column default. Omitted columns use their defaults or NULL, subject to constraints. Return inserted or updated rows after the change and deleted rows as they were before deletion.

Without a filter, an update or deletion targets every row. Apply ordering and slicing to the target rows before changing them. If a backend cannot identify those rows reliably, reject the statement.

```sql
VAIHA velat PISTÄ maksettu = JOO
TIETSÄ MISS tunnus ON NIINKU 1
JA NÄYTÄ VIEL tunnus, määrä;

VIE TOST velat TIETSÄ MISS maksettu ON NIINKU JOO;
```

### Original execution modifiers

| Context | Requested behaviour |
| --- | --- |
| `PAA VITTU` | Skip rows rejected by a data or constraint error, report each as a warning and continue. Other errors abort the statement. |
| `PAA NY` / `PAA SIT` | Execute immediately / queue for deferred execution. A queued insert cannot return rows. |
| `VIE NY` / `KORJAA NY` | Proceed during concurrent reads if the engine permits it. |
| `VIE VITTUUN` / `KORJAA SAATANA` | Request reduced synchronization for that operation. |

The default is ordinary transactional execution. Queuing and reduced synchronization require explicit backend support and opt-in. Reject unsupported combinations before modifying data. A modifier never changes global database settings.

## 6. Schema and administration

```text
create ::= DUUNAA KANTA [JOS EI VIEL OO] name
         | DUUNAA TAULU [JOS EI VIEL OO] table (definition {, definition})
         | DUUNAA OIKOTIE name TOST table (name-list)
         | DUUNAA MAISEMA name NIINKU query
definition ::= name type {constraint}
             | LAINATTU AVAIN (name-list) VIITTAA TOHON table (name-list)
alter  ::= KORJAA [NY] [SAATANA] table TOTANOIN LAIT NIINKU name action
action ::= type {constraint} [(TOHO | TÄHÄ) name]
         | UUSIX type {constraint}
         | VITTUU
other  ::= HEIVAA TAULU [JOS LÖYTYY] table VITTUUN
         | VEDÄ TAULU table TYHJÄX
         | RISTI UUSIX table NIINKU name
         | SELITÄ NY [IHAN OIKEESTI] query
```

The four creation forms produce a database, table, index and view respectively. `JOS EI VIEL OO` suppresses only an existing-object error. `JOS LÖYTYY` suppresses only a missing-object error. The last four forms drop a table, truncate it, rename it and explain a query. `IHAN OIKEESTI` runs the query and collects actual execution statistics.

`KORJAA` adds a column by default. `TOHO` places it after the named column and `TÄHÄ` before it. `UUSIX` changes the type and any explicitly supplied properties, retaining unrelated constraints. `VITTUU` drops the column.

```sql
KORJAA käyttäjät TOTANOIN LAIT NIINKU päivitetty AIKALEIMA;
DUUNAA OIKOTIE velat_käyttäjittäin TOST velat (käyttäjä);
DUUNAA MAISEMA avoimet NIINKU
    VALKKAA * TOST velat TIETSÄ MISS maksettu ON NIINKU VITUT;
```

| Type | SQL equivalent |
| --- | --- |
| `PISKUNEN NUMERO`, `NUMERO`, `VITUNISO NUMERO` | SMALLINT, INTEGER, BIGINT |
| `JOTAI SINNEPÄI`, `PILKKUNUMERO(p,s)` | FLOAT, DECIMAL(p,s) |
| `JOO TAI EI` | BOOLEAN |
| `LÄPPÄ(n)`, `SEPOSTUS`, `MÖNTTI` | VARCHAR(n), TEXT, BLOB |
| `PÄIVÄ`, `AIKALEIMA` | DATE, TIMESTAMP |

Native type names are also valid. Precision, storage limits and time zone behaviour follow the backend.

| Column constraint | SQL equivalent |
| --- | --- |
| `PÄÄAVAIN` | PRIMARY KEY |
| `PAKKO OLLA` | NOT NULL |
| `AINOO LAATUAAN` | UNIQUE |
| `TIETSÄ expression` | DEFAULT |
| `KATO ET (predicate)` | CHECK |
| `AINA YKS LISÄÄ` | Integer identity generated by default |
| `VIITTAA TOHON table (name)` | REFERENCES |

## 7. Functions

Ordinary calls inherit the SQL equivalent's argument types, result type and NULL rules.

| KorsoSQL | SQL equivalent |
| --- | --- |
| `MONTAKS(*)`, `MONTAKS(x)` | COUNT all rows, COUNT non-NULL values |
| `PALJONKS(x)`, `SUUNNILLEE(x)` | SUM, AVG |
| `PIENIN(x)`, `ISOIN(x)` | MIN, MAX |
| `PYÖRISTÄ(x [, n])` | ROUND |
| `IHANSAMA()` | Random real in [0, 1) |
| `NYT()` | CURRENT_TIMESTAMP |
| `KUINKAPITKÄ(s)` | CHAR_LENGTH |
| `HUUDA(s)`, `KUISKAA(s)` | UPPER, LOWER |
| `LIIMAA(a, b, …)` | CONCAT |
| `PÄTKÄ(s, alku [, määrä])` | SUBSTRING with a one-based start |
| `SIISTI(s)` | TRIM |
| `KELPAA(a, b, …)` | COALESCE |
| `TEESIIT(x NIINKU type)` | CAST(x AS type) |

### KorsoSQL originals

The original jokes leave numeric limits open. These definitions make test results reproducible.

- `SAATANAST()` returns the largest signed 64-bit integer, 9223372036854775807.
- `SIMOSTI()` returns 100. This draft gives the neighbour Simo a round number to count to.
- `TYHJII(x)` returns integer 1 for NULL and 0 otherwise.
- `FIKSAA(s)` replaces lowercase `ks` with `x` and `ts` with `z` in one left-to-right pass. Other characters survive unchanged. NULL yields NULL.

## 8. Transactions

| Statement | Meaning |
| --- | --- |
| `NY LÄHTEE` | BEGIN |
| `SE ON SIIN` | COMMIT |
| `EIKU` | ROLLBACK |
| `MUISTA TÄÄ name` | SAVEPOINT |
| `EIKU TAKAS TOHO name` | ROLLBACK TO SAVEPOINT |
| `UNOHA TÄÄ name` | RELEASE SAVEPOINT |

Rollback to a savepoint keeps that savepoint and discards later ones. Releasing it leaves the changes pending until commit. Outside an explicit transaction, a standalone statement runs atomically unless it explicitly requests deferred execution.

## 9. Errors and control flow

```text
signal ::= OHO message | VOI VITTU message | PERKELE [message]
         | SAATANAN PERKELE message
block  ::= YRITÄ statements JOS KUSEE statements HOMMA SELVÄ
if     ::= JOS predicate NII statements [MUUTE statements] HOMMA SELVÄ
```

A message is a non-NULL text expression. A statement sequence contains one or more semicolon-terminated statements. Terminate the whole block with another semicolon after `HOMMA SELVÄ`. A procedural `JOS` takes its first branch only for true.

| Signal | Effect |
| --- | --- |
| `OHO` | Emit a notice and continue. |
| `VOI VITTU` | Emit a warning and continue. |
| `PERKELE` | Raise a catchable error. A new user error has SQLSTATE `P0001`. |
| `SAATANAN PERKELE` | Abort the current transaction and end the session. A handler cannot catch this signal. |

`YRITÄ` establishes an implicit savepoint. Success skips the handler. On a catchable error, undo the protected statements before entering `JOS KUSEE`. A new error in the handler propagates outward. Explicit transaction control is forbidden inside the block. Outside a transaction the block owns its transaction. An uncaught error rolls it back. Within an explicit transaction an uncaught error leaves the transaction failed until rollback or rollback to a prior savepoint.

Bare `PERKELE;` inside a handler rethrows the original error with its message and SQLSTATE intact. Elsewhere it raises `P0001` with the message `Joku meni päin vittua.` The rendered diagnostic is

```text
PERKELE: Joku meni päin vittua.
```

This example uses the initial data from section 1. The handler catches the error and the balance remains 10.

```sql
YRITÄ
    VAIHA velat PISTÄ määrä = määrä + 20
    TIETSÄ MISS tunnus ON NIINKU 1;
    JOS LÖYTYY (VALKKAA * TOST velat
                TIETSÄ MISS tunnus ON NIINKU 1 JA TIETSÄ määrä > 25) NII
        PERKELE 'Nyt meni yli!';
    HOMMA SELVÄ;
JOS KUSEE
    OHO 'Peruttiin koko säätö.';
HOMMA SELVÄ;
```

## 10. Compatibility and acceptance tests

The original page mixes spellings and clause order. Accept `TOTANOI` for `TOTANOIN`, `TOHON` for `TOHO`, `TÄHÄN` for `TÄHÄ` and `SAATANASTI()` for `SAATANAST()`. Accept a trailing order clause after a limit on a simple query, but always sort before slicing. Reject duplicate clauses. Emit the canonical forms in sections 3 and 6.

The original Finnish descriptions of `AINASKI` and `EI AINASKAA` include equality while the printed symbols exclude it. This draft follows the Finnish descriptions. Use `>` and `<` for strict comparisons when porting existing queries.

Run each case independently. Table-dependent tests start from section 1.

| Input | Expected result |
| --- | --- |
| `VALKKAA 5 AINASKI 5, 5 EI AINASKAA 5;` | Two true values |
| `VALKKAA TYHJII(EMT), TYHJII(0), EMT ON NIINKU EMT;` | 1, 0, NULL |
| `VALKKAA FIKSAA('yksi'), FIKSAA('katso');` | `yxi` and `kazo` |
| `VALKKAA 'PAA VITTU' NIINKU "TIETSÄ MISS";` | Literal and column label unchanged |
| `valkkaa 1 niinku lisätty, 2 niinku lisatty;` | Two distinct column names |
| `VALKKAA tunnus TOST velat MUT VAA 1, 1 JA NIINKO JÄRJESTYKSES tunnus ALAS;` | 2 |
| `VALKKAA MONTAKS(*) TOST velat MUT VAA NE PORUKAT JOIL MONTAKS(*) > 2;` | 3 |
| `YRITÄ PERKELE 'Hups'; JOS KUSEE PERKELE; HOMMA SELVÄ;` | `P0001` with message `Hups` |
| `VALKKAA 1 MUT VAA -1;` | Error before execution |

