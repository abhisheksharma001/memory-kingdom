//! The redactor (F-51.3): one pure function, `redact`, that removes the
//! secret formats on its rule list from a text before an adapter stores
//! it (PRD FR-23). It reads no file, no clock, and no network, and writes
//! nothing; the adapter calls it and stores only what it returns.
//!
//! What it promises, and no more (FR-23 as reworded 2026-11-13): a format on
//! `RULES` is not returned; when it cannot run, no text is returned. Secrets
//! in any other form are returned unchanged: a password written in prose, a
//! key in a vendor format not on the list, a secret that is base64-, hex-, or
//! URL-encoded, split across two texts, or wrapped across lines outside a PEM
//! block, the forms the comments of `secret-assignment`, `key-assignment`,
//! `curl-user-password`, `mysql-password`, `netrc-password`,
//! `python-auth-password`, `yaml-secret-block` and the eight rules F-B11c
//! added, `base64-private-key` to `name-value-secret`, name as missed (among
//! them a second `-u` or `-p` in one command, an argument list, Oracle's
//! unquoted `IDENTIFIED BY`, a `_pass` name in lower case, an XML element
//! named with a secret word that has attributes, an attribute other than
//! the few listed between a `key` or `name` and its `value`, the text of
//! an element other than the five settings elements `secret-assignment`
//! lists, a .NET `value` written before its `key`, a bare value after `=>`
//! and a bare name before it (but a `…_key` name), a camel-case `…Key` name
//! off the list or glued in lower case to the word before it, a Python
//! password held in a variable, a JSON value escaped twice, a `=>` value
//! made only of Laravel validation rule names or one Eloquent cast type, a
//! `=>` value under the name `passwords`, and a
//! YAML block under a name at column 17 or more, indented with tabs, or
//! behind a `grep -n` prefix whose file name holds a space, a private key
//! in DER form or in base64 of base64, the last line of a wrapped base64
//! key when it is shorter than 16 characters, every line after the first
//! of a wrapped base64 key whose lines hold anything but base64 after
//! leading spaces or tabs (a `> ` quote, a line number, a trailing space,
//! blank lines between them) wherever its line breaks fall, and all of a
//! wrapped key whose BEGIN line's base64 a line break runs through when its
//! lines are such lines, start with a diff's `+`, hold fewer than 16
//! characters, or are joined by `\n` escapes in one string (`main` stores
//! all of these whole), a session cookie's value right before a `(`
//! (`PHPSESSID=…(expired)`, kept as a call is), an Azure `accountkey=` in
//! lower case, a JWK written as a JavaScript object or as YAML and the
//! `oth` members of a multi-prime RSA key, npm's `_auth` and a Docker
//! `identitytoken`, a JWK or a Docker `auth` member written as a Python
//! `repr` (single quotes) or held as the members of a structured tool
//! result, a session cookie under a name other than the framework defaults
//! `session-cookie` lists or written as a cookie jar's tab-separated line,
//! a JSON or Python name and value, or a HAR entry, an AWS secret access
//! key with no access key id on its line (as the AWS CLI's table output
//! writes it), an ODBC `PWD=` with no `;` before it or a space after its `=`
//! (`;Pwd = <value>;`, which ADO.NET reads but which is rare) or in quotes
//! (`;Pwd='…';`, as ADO.NET quotes a value that holds a `;`), and a
//! name/value pair written with `value` first, written on one line in HCL
//! (`{ name = …, value = … }`) or as a YAML flow pair, held as YAML inside
//! a JSON string with `\n` escapes, written as SSM's `Name` and `Value`
//! output, or held as two members of a structured tool result), the part
//! of an Atlassian API token after a `+` or `/` in it (the match ends
//! there), or the whole token, with nothing counted, when fewer than 20 of
//! its characters come before the first one (F-B11d's attack round, A4),
//! every part but the first of such a token split by a line break, a shell
//! `\` continuation, a zero-width character or a `/`, though the token is
//! counted (A1), such a token in base64 (`echo -n email:token | base64`,
//! as Atlassian's Basic-auth page has users write it, or a Kubernetes
//! Secret's `data` under a name that is not a secret name; A3), the 8 hex
//! digits after a token's `=` written `%3D` or `\u003d` when a letter,
//! digit or `_` follows them, and after an `=` written any other way
//! (`%253D`, encoded twice, or the HTML entity `&#61;`; F-B11d's senior
//! review, n4; `main` keeps the whole token), a Bitbucket access token
//! (`ATCTT3x…`) or app password (`ATBB…`), an Atlassian token from before
//! the `ATATT3x` header, an OpenAI key that starts `sk-` with no `T3BlbkFJ`
//! in it and no listed prefix (F-B11d), a legacy OpenAI key split by a line
//! break before the 20th character after its `T3BlbkFJ` (anywhere in a key
//! of the reported 51 characters) or with a `-` written `\u002d`, kept
//! whole as on `main` (n5), the F-B11e1 forms its rules' comments name as
//! missed (MariaDB's `password('…')` in lower case outside a `password =`
//! value, a dotenv line's spaces around `=` after a `_PASS` name, a
//! secret-named name other than a `_PASS` or `MYSQL_PWD` name after
//! Dockerfile's `ENV`, csh's `setenv` or fish's `set` and a space, a
//! Dockerfile `ENV` value on a continuation line, a remote command in
//! quotes after `ssh`, `mysql` behind a wrapper not listed in
//! `wrapped-mysql-password`'s comment (`nice`, `flock`, `xargs`, `gcloud
//! compute ssh`), a bare password that starts with `<`, `[`, `{`, `$`, a backtick or a `\`
//! before a letter, a digit, a `$`, another `\` or a character outside
//! ASCII, or, after a password flag, `docker login -p` or a shell's
//! setting of a secret, with `-` or `=`, or, after a password flag `main`
//! did not read (one dash, `_` or nothing between words, camel case) or a
//! shell's setting of a secret, with `(`, or, after a single-dash password
//! flag, with `/`, an `aws configure set` value under a name that is not
//! an AWS secret's, a MySQL `REPLACE` value holding a doubled `''`, the
//! part after a `\'` of an `IDENTIFIED BY` value (`secret-assignment`'s,
//! which ends at the first quote), `SET PASSWORD FOR … = '…'`'s new
//! password, a later `mysql` command's password when a stray quote
//! between it and an earlier `mysql` command on the line pairs with the
//! quote after its `-p`, and `mysql` behind a wrapper other than
//! `docker|podman|kubectl exec` at a path whose last folder neither ends
//! in `bin` nor is `.` or `..` (`timeout 10 /opt/mysql-8/mysql`) or that
//! holds a character other than ASCII letters, digits and `_.~/+@%${}:-`
//! before its last `/`, or after a container, host, image or duration
//! word holding a character outside printable ASCII; `main` stores all of
//! these too), and the text of an XML element whose name holds `ſ`
//! anywhere but for an `s` of `secret`, `password` or `passwd`, or holds
//! the Kelvin sign `K` (`<paſſphrase>…</paſſphrase>`,
//! `<ſome_password>…</ſome_password>`; `main`, reading the name in Unicode
//! letter case, takes it; F-B11e1's attack round, M3, its second fix
//! round, and its senior review, finding 6), and a secret
//! glued inside an earlier match of the same rule that starts more than
//! `RESCAN_BYTES` (1,024) bytes before that match's end. Personal data (names, email addresses) is not touched
//! at all.
//!
//! It also removes text that is not a secret: the costs each rule's
//! comment and §11 of docs/intentions-v1.md name. Among them, a value
//! under a secret-word name is removed even when it is not a secret, a
//! file path (`GOOGLE_APPLICATION_CREDENTIALS`, `POSTGRES_PASSWORD_FILE`),
//! a number (`TOKEN_TTL`) or a flag, both as `NAME=value`
//! (`secret-assignment`) and as a name/value pair (`name-value-secret`);
//! code that sets `;pwd=` loses its value (`odbc-password`); and code that
//! sets a `…_session` name to a dotted name holding a digit, with no call
//! after it, loses that name (`session-cookie`); a placeholder of 20 or
//! more letters, digits, `_`, `-` or `=` after `ATATT3x` goes
//! (`atlassian-api-token`), and so does a run of 20 or more letters,
//! digits, `_` or `-`, `T3BlbkFJ` and 20 more after any `sk-`, a
//! hyphenated name's `…sk-` included, and so does base64 or base64url text
//! that holds `T3BlbkFJ` with an `sk-` 20 or more characters before it in
//! the same run, from that `sk-` on, counted as a key (`openai-key`;
//! F-B11d's attack round, O1). Since F-B11e1, a single-dash or joined
//! password flag's next word goes (a Go help line's type word,
//! `  -password string`, the next word of prose naming the flag, a macOS
//! `networksetup -setpppoepassword` service's name, a quoted variable
//! (`-password "pass:${PW}"`, as `--password "$PW"` on `main`), the word
//! after `-p` glued to a value that ends in `password` or `passwd`, as in
//! `mysql -ppassword app`), and after a wrapper (`wrapped-mysql-password`:
//! `docker`, `docker-compose`, `podman`, `kubectl`, `ssh`, `timeout`) a
//! host or argument named `mysql…`, or a path ending in `bin/mysql…`,
//! after another flag's value loses a port or value glued to a later `-p`
//! in the same command (`ssh -l root mysql -p2222`). The counts are per rule and can
//! overlap: one secret can be counted under more than one rule (an
//! Atlassian token after `export JIRA_API_TOKEN=` under
//! `atlassian-api-token` and `secret-assignment`, a legacy key after
//! `Authorization: Bearer` under three, `SET PASSWORD = PASSWORD('…')`
//! under `secret-assignment` and `sql-password`), so they are not to be
//! added up (O2).
//!
//! Every rule was written from the format the vendor or standard publishes
//! (the F-51.3 and F-51.12 tickets, and the comments of the rules F-B11a,
//! F-B11b, F-B11c and F-B11e1 added or widened, give each source and the
//! date it was read), except as follows. `secret-assignment`, `key-assignment`,
//! `yaml-secret-block` and `name-value-secret` are this module's own rules,
//! not formats anyone publishes (the forms they read are published; which
//! names hold a secret is this module's choice). `openai-key`'s
//! `sk-proj-` and `sk-svcacct-` are on no OpenAI page: they come from
//! secondary sources (an OpenAI community forum post, the maskflare.com
//! detector page and trivy issue #10794), and that trivy issue proposes the
//! same `sk-(?:proj|svcacct|admin)-` alternation `openai-key` starts with.
//! F-B11d's two shapes are on no vendor page either: Atlassian publishes no
//! token format, so `atlassian-api-token`'s `ATATT3x` header rests on a
//! user's report on Atlassian's community forum, and `openai-key`'s legacy
//! form (`T3BlbkFJ` inside) on OpenAI's own open-source code and users'
//! reports on OpenAI's forum (the two comments give each source and date).
//! No other rule text was taken from another scanner.

use regex::Regex;
use std::sync::OnceLock;

/// The most bytes `redact` scans. A longer text is withheld whole
/// (`Withheld::TooLarge`), never cut and scanned in part.
pub const REDACT_SCAN_MAX_BYTES: usize = 1 << 20;

/// How far back from the end of its furthest match a rule searches again
/// (F-51.3b). A match that starts inside an earlier match of the same rule
/// is found when it starts at most this many bytes before that end.
const RESCAN_BYTES: usize = 1024;

/// Rules whose search starts again at the end of each match, not one byte
/// into it (F-B11d's attack round, S1 and S2). Every character such a
/// pattern can match up to its last unbounded greedy repetition, its
/// prefix's included, is in that repetition's class, so that part of a
/// match ends where the run of that class it starts in ends; after it comes
/// at most a tail that starts with a character outside the class and in
/// which no match can start. A match that starts inside another therefore
/// ends at the same byte: it adds no span, and as its secret ends where the
/// one counted ends, no count. `openai-key` is `sk-` and its `proj-`,
/// `svcacct-` or `admin-` prefix or a legacy key, all `[A-Za-z0-9_-]`, with
/// no tail; `atlassian-api-token` is `ATATT3x` and `[A-Za-z0-9_=-]`, with a
/// tail of `%3D` or `\u003d` and 8 hex digits that must end at a word edge,
/// so an `A` among them cannot start `ATATT3x` (without the edge,
/// `…\u003Da4E3aB7ATATT3x…` took the `A` and hid the token after it).
/// Starting again from each glued `sk-` or `ATATT3x` of a line of about 1 KB
/// cost a search to the line's end each, about a second per megabyte. A
/// test checks the property for each id here.
const RESUME_AT_MATCH_END: [&str; 2] = ["openai-key", "atlassian-api-token"];

/// A bare value's first character in `curl-user-password`,
/// `mysql-password` and `wrapped-mysql-password`, and `main`'s, which may
/// not be `-` or `=`, takes no `\` (F-B11e1's first build widened it) and
/// no Unicode space (`wrapped-mysql-password`'s value is bounded by ASCII
/// spaces only, `main`'s by any `\s`; the fourth fix round's sweep):
/// for each rule, the two strings in its pattern and the variant's. After
/// a value that `main`'s start would not take, a later password in the
/// same command is read with the variant (`first_value_variant`; the
/// senior review r2, finding C). A test checks that each pattern holds
/// its string once.
const FIRST_VALUE_STARTS: [(&str, &str, &str); 3] = [
    ("curl-user-password", r#"(?P<u>(?:[^\s'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])"#, r#"(?P<u>[^\s'"<\[{$\\`=-]"#),
    ("mysql-password", r#"(?P<u>(?:[^\s'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])"#, r#"(?P<u>[^\s'"<\[{$\\`=-]"#),
    ("wrapped-mysql-password", r#"(?P<u>(?:[^ \t\n\r\f\x0B'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])"#, r#"(?P<u>[^\s'"<\[{$\\`=-]"#),
];

/// The variant of `id`'s pattern with `main`'s first value character
/// (`FIRST_VALUE_STARTS`), compiled once; `None` for any other rule.
fn first_value_variant(id: &str) -> Option<&'static Regex> {
    static VARIANTS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    VARIANTS
        .get_or_init(|| {
            FIRST_VALUE_STARTS
                .iter()
                .filter_map(|(rule, new, old)| {
                    let pattern = RULES.iter().find(|r| r.id == *rule)?.pattern;
                    Regex::new(&pattern.replacen(new, old, 1)).ok().map(|regex| (*rule, regex))
                })
                .collect()
        })
        .iter()
        .find(|(rule, _)| *rule == id)
        .map(|(_, regex)| regex)
}

/// What a removed secret is replaced with. It matches no rule, so `redact`
/// of its own output changes nothing, except in one class of inputs
/// (F-51.3a, issue #230): when the first pass removes text that had stopped
/// a value rule (a `secret-assignment` value, bare or quoted, or a
/// `url-password` user name or password), or had stood before a
/// `bearer-token`'s word with no word boundary, that rule can match on the second
/// pass, which may then also replace the `[REDACTED]` together with kept
/// text next to it and, for a user name, the password after it, up to that
/// rule's own stop characters (for a bare value: whitespace, a quote, `,` or
/// `;`). Also (F-B11a): a second `-u` or `-p` in one command, which
/// `curl-user-password` or `mysql-password` leaves, is removed only if
/// `redact` runs again on its own output, as that run reads on past the
/// first value once it is `[REDACTED]`; the recorder redacts once, so the
/// stored text keeps it. The class is described from observed cases, not
/// proved for every input. It never brings back anything the first pass
/// removed.
pub const REDACTED: &str = "[REDACTED]";

/// Why `redact` returned no text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Withheld {
    /// The text is longer than `REDACT_SCAN_MAX_BYTES`.
    TooLarge,
    /// The rules could not be compiled, so nothing was scanned.
    ScanError,
}

impl Withheld {
    /// The reason as stored text: `too_large` or `scan_error`.
    pub fn as_text(self) -> &'static str {
        match self {
            Self::TooLarge => "too_large",
            Self::ScanError => "scan_error",
        }
    }
}

/// The result of `redact`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Redacted {
    /// The text with every match replaced by `REDACTED` and every
    /// `<private>` block replaced by one space. `counts` lists, in rule
    /// order, each rule id that matched and how many times; `private-tag`
    /// counts the `<private>` blocks. It never holds any part of a secret.
    Text {
        text: String,
        counts: Vec<(&'static str, usize)>,
    },
    /// No text: the caller stores none of the input.
    Withheld(Withheld),
}

/// One rule: an id for the counts, and a pattern for the `regex` crate. When
/// the pattern has named groups, only the named group that took part in the
/// match is replaced (a name or a user name before it stays); otherwise the
/// whole match is. No rule has a named group that is not a secret.
struct Rule {
    id: &'static str,
    pattern: &'static str,
}

/// The value `key-assignment` removes (F-51.12), written once for its three
/// named groups: 16 or more characters of letters, digits, `_`, `-`, `+`,
/// `/`, `=` and `.`, at least one a digit, not ending in `.`. The `regex`
/// crate has no look-around, so each branch fixes where the first digit is:
/// first, after 1 to 14 other characters, or after 15 or more; only one
/// branch can match a given value.
macro_rules! key_value {
    () => {
        concat!(
            r"(?:[0-9][A-Za-z0-9_+/=.-]{14,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{1}[0-9][A-Za-z0-9_+/=.-]{13,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{2}[0-9][A-Za-z0-9_+/=.-]{12,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{3}[0-9][A-Za-z0-9_+/=.-]{11,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{4}[0-9][A-Za-z0-9_+/=.-]{10,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{5}[0-9][A-Za-z0-9_+/=.-]{9,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{6}[0-9][A-Za-z0-9_+/=.-]{8,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{7}[0-9][A-Za-z0-9_+/=.-]{7,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{8}[0-9][A-Za-z0-9_+/=.-]{6,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{9}[0-9][A-Za-z0-9_+/=.-]{5,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{10}[0-9][A-Za-z0-9_+/=.-]{4,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{11}[0-9][A-Za-z0-9_+/=.-]{3,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{12}[0-9][A-Za-z0-9_+/=.-]{2,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{13}[0-9][A-Za-z0-9_+/=.-]{1,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{14}[0-9][A-Za-z0-9_+/=.-]{0,}[A-Za-z0-9_+/=-]",
            r"|[A-Za-z_+/=.-]{15,}[0-9](?:[A-Za-z0-9_+/=.-]*[A-Za-z0-9_+/=-])?)",
        )
    };
}

/// A name `secret-assignment` and `yaml-secret-block` take for a secret's
/// (F-51.3, F-51.3c), written once for the branches that need it (F-B11b):
/// letters, digits,
/// `_`, `.` and `-` around a secret word, but not the plural `tokens` or
/// `tokeniz…`. It is read in any letter case.
macro_rules! secret_name {
    () => {
        r#"[A-Za-z0-9_.-]*(?:(?:secret|passw(?:or)?d|passphrase|api[_-]?key|access[_-]?key|private[_-]?key|credentials?)[A-Za-z0-9_.-]*|token(?:(?:[A-HJ-RT-Z0-9_.-]|I[A-Y0-9_.-]|S[A-Z])[A-Za-z0-9_.-]*|I)?)"#
    };
}

/// `secret_name!()` as an XML element's name in `secret-assignment`, read
/// in ASCII letter case (`(?-u:…)`, F-B11e1's attack round, M3), which
/// costs far fewer automaton states than Unicode's, except that `ſ`
/// (U+017F, which Unicode case folding makes `s`) may stand for an `s` of
/// `secret`, `password` or `passwd`, as `main` read them (second fix
/// round, item 2). Anywhere else in the name (`<ſome_password>`), `ſ`
/// and the Kelvin sign keep the element's text (F-B11e1's senior review,
/// finding 6). With `ſ` for every `s` and the Kelvin sign for every
/// `k` the rule would have 2,096 states, more than `main`'s 2,056. Keep it
/// in step with `secret_name!()`.
macro_rules! secret_element_name {
    () => {
        r#"(?-u:[A-Za-z0-9_.-]*(?:(?:(?:s|ſ)ecret|pa(?:s|ſ)(?:s|ſ)w(?:or)?d|passphrase|api[_-]?key|access[_-]?key|private[_-]?key|credentials?)[A-Za-z0-9_.-]*|token(?:(?:[A-HJ-RT-Z0-9_.-]|I[A-Y0-9_.-]|S[A-Z])[A-Za-z0-9_.-]*|I)?))"#
    };
}

/// The text between a backslash-escaped pair of quotes (F-B11b), as JSON
/// inside a JSON string writes a quoted value (RFC 8259 section 7: a
/// quotation mark inside a string is escaped, `\"`): any run that holds no
/// line break and no `\"`. It is read pair by pair, as the inner string's
/// own escapes are written escaped once more (attack round, 2026-12-25): an
/// escaped backslash `\\` and the character after it are one piece, so an
/// inner `\"` (written `\\\"`) is part of the value and an inner `\\`
/// before the closing quote (written `\\\\`) still ends it.
macro_rules! escaped_value {
    () => {
        r#"(?:[^"\\\n]|\\[^"\\\n]|\\\\(?:[^"\\\n]|\\[^\n]))+"#
    };
}

/// A YAML block header under a secret name, up to its `|` or `>` (F-B11b):
/// the name, in quotes or not, then `:`, up to two tags or anchors and the
/// indicator. An anchor may hold any character but a space (YAML 1.2.2,
/// [102] `ns-anchor-char`), so a tag or anchor is any run with no space
/// after its `!` or `&`. The name is read in ASCII letter case.
macro_rules! yaml_header {
    () => {
        concat!(r#"["']?(?-u:"#, secret_name!(), r#")["']?[ \t]*:[ \t]*(?:[!&][^\s]*[ \t]+){0,2}[|>]"#)
    };
}

/// The line prefixes a tool writes before each line of a YAML file (attack
/// round, 2026-12-25): a diff's `-`, `+` or space (`yaml_diff_lead!`), and
/// `cat -n`'s number and tab or `grep -n`'s file, number and `:` (`-` on a
/// context line; `yaml_number_lead!`).
macro_rules! yaml_diff_lead {
    () => {
        r#"[-+ ]"#
    };
}
macro_rules! yaml_number_lead {
    () => {
        r#"(?:[ ]*[0-9]+\t|(?:[^\s:]+[:-])?[0-9]+[:-])"#
    };
}

/// One branch of `yaml-secret-block` (F-B11b): a secret name at a line's
/// start after `$prefix` (its indent), then `:`, up to two tags or anchors,
/// a `|` or `>` header and a comment, and the block's lines, each indented
/// at least as far as `$content` says (one more space than the name); blank
/// lines between them belong to the block. The block is the named group
/// `$group`, from its first character to the end of its last line. The
/// `diff` and `number` forms read the same with that line prefix before the
/// header's indent and before each block line's; a blank line's may be
/// missing.
macro_rules! yaml_block {
    (plain $prefix:literal, $content:literal, $group:literal) => {
        concat!(
            r#"(?m:^)"#, $prefix, yaml_header!(),
            r#"(?:[1-9][-+]?|[-+][1-9]?)?[ \t]*(?:#[^\r\n]*)?\r?\n(?:[ \t]*\r?\n)*"#,
            $content, r#"[ \t]*(?P<"#, $group, r#">[^\s][^\r\n]*(?:\r?\n(?:[ \t]*\r?\n)*"#, $content, r#"[^\r\n]*)*)"#,
        )
    };
    (diff $prefix:literal, $content:literal, $group:literal) => {
        yaml_block!(yaml_diff_lead!(), $prefix, $content, $group)
    };
    (number $prefix:literal, $content:literal, $group:literal) => {
        yaml_block!(yaml_number_lead!(), $prefix, $content, $group)
    };
    ($lead:expr, $prefix:literal, $content:literal, $group:literal) => {
        concat!(
            r#"(?m:^)"#, $lead, $prefix, yaml_header!(),
            r#"(?:[1-9][-+]?|[-+][1-9]?)?[ \t]*(?:#[^\r\n]*)?\r?\n(?:"#, $lead, r#"?[ \t]*\r?\n)*"#,
            $lead, $content, r#"[ \t]*(?P<"#, $group, r#">[^\s][^\r\n]*(?:\r?\n(?:"#, $lead, r#"?[ \t]*\r?\n)*"#,
            $lead, $content, r#"[^\r\n]*)*)"#,
        )
    };
}

/// `yaml-secret-block`'s branches for a name at column 0 to 15, one per
/// column, in one form of `yaml_block!`.
macro_rules! yaml_blocks {
    ($form:ident $y0:literal, $y1:literal, $y2:literal, $y3:literal, $y4:literal, $y5:literal, $y6:literal, $y7:literal, $y8:literal, $y9:literal, $y10:literal, $y11:literal, $y12:literal, $y13:literal, $y14:literal, $y15:literal) => {
        concat!(
            yaml_block!($form "", " {1}", $y0),
            r"|", yaml_block!($form " {1}", " {2}", $y1),
            r"|", yaml_block!($form "(?: {2}|- )", " {3}", $y2),
            r"|", yaml_block!($form "(?: {3}| {1}- )", " {4}", $y3),
            r"|", yaml_block!($form "(?: {4}| {2}- )", " {5}", $y4),
            r"|", yaml_block!($form "(?: {5}| {3}- )", " {6}", $y5),
            r"|", yaml_block!($form "(?: {6}| {4}- )", " {7}", $y6),
            r"|", yaml_block!($form "(?: {7}| {5}- )", " {8}", $y7),
            r"|", yaml_block!($form "(?: {8}| {6}- )", " {9}", $y8),
            r"|", yaml_block!($form "(?: {9}| {7}- )", " {10}", $y9),
            r"|", yaml_block!($form "(?: {10}| {8}- )", " {11}", $y10),
            r"|", yaml_block!($form "(?: {11}| {9}- )", " {12}", $y11),
            r"|", yaml_block!($form "(?: {12}| {10}- )", " {13}", $y12),
            r"|", yaml_block!($form "(?: {13}| {11}- )", " {14}", $y13),
            r"|", yaml_block!($form "(?: {14}| {12}- )", " {15}", $y14),
            r"|", yaml_block!($form "(?: {15}| {13}- )", " {16}", $y15),
        )
    };
}

/// `yaml-secret-block`'s branches in each form. The rule tries the diff
/// form first: on a header indented by a space it reads what the plain form
/// reads (a context line's space and one less indent ask for the same
/// block lines) and also the `-` and `+` lines a diff writes into a block.
macro_rules! yaml_diff_blocks {
    () => {
        yaml_blocks!(diff "d0", "d1", "d2", "d3", "d4", "d5", "d6", "d7", "d8", "d9", "d10", "d11", "d12", "d13", "d14", "d15")
    };
}
macro_rules! yaml_plain_blocks {
    () => {
        yaml_blocks!(plain "y0", "y1", "y2", "y3", "y4", "y5", "y6", "y7", "y8", "y9", "y10", "y11", "y12", "y13", "y14", "y15")
    };
}
macro_rules! yaml_number_blocks {
    () => {
        yaml_blocks!(number "n0", "n1", "n2", "n3", "n4", "n5", "n6", "n7", "n8", "n9", "n10", "n11", "n12", "n13", "n14", "n15")
    };
}

/// `yaml-secret-block`'s pattern, named so `redact` can tell the rule's
/// regex and search it from header lines only (S1, attack round,
/// 2026-12-25; `YamlSearch`).
const YAML_SECRET_BLOCK: &str = concat!(r#"(?i)"#, yaml_diff_blocks!(), r"|", yaml_plain_blocks!(), r"|", yaml_number_blocks!());

/// A name that `key-assignment` reads (F-51.12, F-B11b): one ending in
/// `_key` or `-key` in any letter case, or a camel-case `…Key` after a
/// listed word that starts the name, follows `_`, `.` or `-`, or starts
/// with a capital (attack round, 2026-12-25, R2: not the end of a longer
/// word, as `designKey` or `observerKey`).
macro_rules! key_name {
    () => {
        concat!(
            r#"(?:(?i:[A-Za-z0-9_.-]*[_-]key)|(?:(?:[A-Za-z0-9_.-]*[_.-]|(?-u:\b))"#,
            r#"(?i:auth|sign|signing|signature|encryption|decryption|hmac|master|shared|account|subscription|service|server|admin|license|licence|webhook)"#,
            r#"|[A-Za-z0-9_.-]*(?:A(?i:uth|ccount|dmin)|S(?i:ign|igning|ignature|hared|ubscription|ervice|erver)|E(?i:ncryption)|D(?i:ecryption)|H(?i:mac)|M(?i:aster)|L(?i:icense|icence)|W(?i:ebhook)))Key)"#,
        )
    };
}

/// Laravel's validation rule names, as "Available Validation Rules" lists
/// them (https://laravel.com/docs/12.x/validation and its source
/// https://raw.githubusercontent.com/laravel/docs/12.x/validation.md, and the
/// 13.x page at https://laravel.com/docs/validation, all read live
/// 2026-12-25; 13.x adds `array_keys`; the index's last entry, `sometimes`,
/// links to "Validating When Present"). A `=>` value made only of these,
/// each with or without `:` and its parameters, joined by `|`, is a rule
/// list (R1, attack round, 2026-12-25): `secret-assignment` does not take it.
const LARAVEL_RULES: &[&str] = &[
    "accepted", "accepted_if", "active_url", "after", "after_or_equal", "anyOf", "alpha", "alpha_dash", "alpha_num",
    "array", "array_keys", "ascii", "bail", "before", "before_or_equal", "between", "boolean", "confirmed", "contains",
    "doesnt_contain", "current_password", "date", "date_equals", "date_format", "decimal", "declined", "declined_if",
    "different", "digits", "digits_between", "dimensions", "distinct", "doesnt_start_with", "doesnt_end_with", "email",
    "encoding", "ends_with", "enum", "exclude", "exclude_if", "exclude_unless", "exclude_with", "exclude_without",
    "exists", "extensions", "file", "filled", "gt", "gte", "hex_color", "image", "in", "in_array", "in_array_keys",
    "integer", "ip", "ipv4", "ipv6", "json", "lt", "lte", "lowercase", "list", "mac_address", "max", "max_digits",
    "mimetypes", "mimes", "min", "min_digits", "multiple_of", "missing", "missing_if", "missing_unless", "missing_with",
    "missing_with_all", "not_in", "not_regex", "nullable", "numeric", "present", "present_if", "present_unless",
    "present_with", "present_with_all", "prohibited", "prohibited_if", "prohibited_if_accepted", "prohibited_if_declined",
    "prohibited_unless", "prohibits", "regex", "required", "required_if", "required_if_accepted", "required_if_declined",
    "required_unless", "required_with", "required_with_all", "required_without", "required_without_all",
    "required_array_keys", "same", "size", "starts_with", "string", "timezone", "unique", "uppercase", "url", "ulid",
    "uuid", "sometimes",
];

/// Eloquent's cast types, as "Attribute Casting" lists them
/// (https://laravel.com/docs/12.x/eloquent-mutators, read live 2026-12-25),
/// less the three written as a class (`AsFluent::class`, …), which are not
/// quoted. A `=>` value that is one of these, with or without `:` and its
/// parameters (`decimal:2`, `encrypted:array`), is a cast, not a password
/// (B2, senior review, 2026-12-25): Laravel's default `app/Models/User.php`
/// casts `'password' => 'hashed'`.
const LARAVEL_CASTS: &[&str] = &[
    "array", "boolean", "collection", "date", "datetime", "immutable_date", "immutable_datetime", "decimal", "double",
    "encrypted", "float", "hashed", "integer", "object", "real", "string", "timestamp",
];

/// The rule list. The order matters: a PEM block is removed before the
/// rules that could match pieces of it, and the vendor formats before the
/// generic rules, so `counts` names the most specific rule. Each vendor rule
/// is written from the vendor's own page, read live on 2026-11-13 (the F-51.3
/// ticket lists the page for each); where the vendor states no length, the
/// minimum length here is this module's choice.
const RULES: &[Rule] = &[
    // RFC 7468 section 2 (`PRIVATE KEY`, `ENCRYPTED PRIVATE KEY`), OpenSSL's
    // older `RSA`/`EC`/`DSA PRIVATE KEY`, OpenSSH's `OPENSSH PRIVATE KEY`
    // (sshkey.c), and OpenPGP's `PGP PRIVATE KEY BLOCK` (RFC 9580 section
    // 6.2). A block with no END line is removed to the end of the text.
    Rule { id: "pem-private-key", pattern: r"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----(?s:.*?)(?:-----END (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----|\z)" },
    // GitHub: ghp_, gho_, ghu_, ghr_ (Base62), github_pat_, and ghs_ (since
    // 2026 also a ~520-character JWT with dots and dashes; GitHub's own
    // pattern is ghs_[A-Za-z0-9.\-_]{36,}).
    Rule { id: "github-token", pattern: r"(?:gh[pour]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,}|ghs_[A-Za-z0-9._-]{36,})" },
    // GitLab's table of token prefixes.
    Rule { id: "gitlab-token", pattern: r"(?:glpat|gloas|gldt|glrtr|glrt|glcbt|glptt|glft|glimt|glagent|glwt|glsoat|glffct)-[A-Za-z0-9_-]{20,}" },
    Rule { id: "npm-token", pattern: r"npm_[A-Za-z0-9]{30,}" },
    // PyPI states pypi-[A-Za-z0-9-_]{85,}.
    Rule { id: "pypi-token", pattern: r"pypi-[A-Za-z0-9_-]{85,}" },
    Rule { id: "huggingface-token", pattern: r"hf_[A-Za-z0-9]{20,}" },
    Rule { id: "docker-token", pattern: r"dckr_(?:pat|oat)_[A-Za-z0-9_-]{20,}" },
    // Vault: hvs., hvb., hvr., then "24 or more" characters.
    Rule { id: "vault-token", pattern: r"hv[sbr]\.[A-Za-z0-9_-]{24,}" },
    // Sentry's own patterns: sntryu_ (64 hex), sntrys_ and sntryc_ (base64
    // with an inner _), sntryh_, and the reserved sntrya_ and sntryi_.
    Rule { id: "sentry-token", pattern: r"sntry[usachi]_[A-Za-z0-9+/=_-]{40,}" },
    Rule { id: "grafana-token", pattern: r"(?:glsa_[A-Za-z0-9_]{20,}|glc_[A-Za-z0-9+/=]{20,})" },
    Rule { id: "tailscale-key", pattern: r"tskey-(?:api|auth|client|scim|webhook)-[A-Za-z0-9-]{20,}" },
    // Doppler states [a-zA-Z0-9]{40,44} after each prefix; dp.st. may carry
    // a config name first.
    Rule { id: "doppler-token", pattern: r"dp\.(?:(?:ct|pt|sa|said|scim|audit)\.|st\.(?:[a-z0-9_-]{2,35}\.)?)[A-Za-z0-9]{40,}" },
    Rule { id: "linear-key", pattern: r"lin_(?:api|oauth)_[A-Za-z0-9]{20,}" },
    Rule { id: "buildkite-token", pattern: r"bk(?:ua|aa|aj|ct|tx)_[A-Za-z0-9]{20,}" },
    // AWS: AKIA (access key) and ASIA (temporary) ids; AWS states 16 to 128
    // characters in all.
    Rule { id: "aws-access-key-id", pattern: r"(?:AKIA|ASIA)[A-Z0-9]{12,}" },
    // Google: API keys (AIza), and OAuth access tokens (ya29.), which
    // Google calls opaque and shows only in examples; they count here.
    Rule { id: "google-api-key", pattern: r"(?:AIza[A-Za-z0-9_-]{20,}|ya29\.[A-Za-z0-9._-]{20,})" },
    // Slack: xoxb-, xoxp-, xoxe- (rotation), xapp-, xwfp-.
    Rule { id: "slack-token", pattern: r"(?:xox[bpe]|xapp|xwfp)-[A-Za-z0-9-]{10,}" },
    // Slack: incoming webhooks (services/) and workflow webhook triggers
    // (triggers/: "The request URLs all start with https://hooks.slack.com/triggers").
    Rule { id: "slack-webhook", pattern: r"hooks\.slack\.com/(?:services|triggers)/(?P<s>[A-Za-z0-9_/-]{10,})" },
    Rule { id: "discord-webhook", pattern: r"discord(?:app)?\.com/api/(?:v[0-9]+/)?webhooks/[0-9]+/(?P<s>[A-Za-z0-9_-]{10,})" },
    // Stripe: secret and restricted keys, live and test; organization keys
    // (`sk_org`: "All organization API keys are secrets"); webhook signing
    // secrets. Publishable pk_ keys are public and stay.
    Rule { id: "stripe-key", pattern: r"(?:(?:sk|rk)_(?:live|test)_[A-Za-z0-9]{10,}|sk_org_[A-Za-z0-9_]{10,}|whsec_[A-Za-z0-9+/=]{10,})" },
    Rule { id: "sendgrid-key", pattern: r"SG\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}" },
    // Anthropic: sk-ant- (API keys sk-ant-api03-..., admin sk-ant-admin...).
    Rule { id: "anthropic-key", pattern: r"sk-ant-[A-Za-z0-9_-]{20,}" },
    // OpenAI: project (sk-proj-), service-account (sk-svcacct-) and admin
    // (sk-admin-) keys. Only sk-admin- is on an OpenAI page, in an example
    // value (API reference, "Create admin API key", read 2026-12-10); the
    // other two come from secondary sources (the F-51.12 ticket names them)
    // and are low confidence. No length is stated: 20 is this module's
    // choice, so the example `sk-admin-1234abcd` is not caught. No left
    // edge, as for `anthropic-key`: a key glued to a letter in front still
    // goes. Cost (pinned): a hyphenated name holding `sk-proj-`, `sk-admin-`
    // or `sk-svcacct-` and 20 more name characters loses that part.
    // F-B11d: and a legacy user key, `sk-` with `T3BlbkFJ` (the base64 of
    // `OpenAI`) inside, 20 or more letters, digits, `_` or `-` on each side.
    // No OpenAI page states that form either. OpenAI's own code reads an
    // OpenAI key that way: its open-source coding agent on GitHub (the
    // `openai` organisation) at commit
    // 966b4b198f0ab6743ef3b98460abec5cd198d910 (read 2026-12-28), in
    // network-proxy/src/credential_broker/providers/openai.rs, lists the
    // prefixes `sk-proj-`, `sk-svcacct-`, `sk-admin-` and `sk-`, the
    // `credential_watermark` `T3BlbkFJ` and a shortest key of 51 characters
    // (`sk-`, 20, the marker, 20); credential_broker/matching.rs asks for the
    // marker; and credential_broker_tests.rs builds a legacy key with a `-`
    // before the marker, so a `-` is allowed there, and `sk-None-` user keys
    // (https://community.openai.com/t/incorrect-api-is-generated-in-the-openai-account/879912,
    // read live 2026-12-28) that hold the marker go too. The 20 and 20 are
    // users' reports on OpenAI's forum
    // (https://community.openai.com/t/what-are-the-valid-characters-for-the-apikey/288643,
    // read live 2026-12-28: "sk-[20 characters]T3BlbkFJ[20 characters]").
    // Low confidence, as for `sk-proj-`. A branch, not a rule: the match is
    // the key from its `sk-`, so the search loop's property holds (F-51.3b),
    // and the trace names the vendor's rule as for the other prefixes.
    // Missed: an `sk-` key with no marker. Cost: 20 or more such characters,
    // the marker and 20 more after any `sk-` (as in `task-`), a `-` or `_`
    // run glued after a key, and base64 or base64url text that holds the
    // marker with an `sk-` 20 or more characters before it in the same run,
    // from that `sk-` on (F-B11d's attack round, O1).
    Rule { id: "openai-key", pattern: r"sk-(?:(?:proj|svcacct|admin)-[A-Za-z0-9_-]{20,}|[A-Za-z0-9_-]{20,}T3BlbkFJ[A-Za-z0-9_-]{20,})" },
    Rule { id: "supabase-secret-key", pattern: r"sb_secret_[A-Za-z0-9_-]{10,}" },
    Rule { id: "digitalocean-token", pattern: r"do[por]_v1_[A-Za-z0-9]{20,}" },
    Rule { id: "shopify-token", pattern: r"shp(?:at|pa)_[A-Za-z0-9]{20,}" },
    // Replicate: "40-character strings that always start with r8_".
    Rule { id: "replicate-token", pattern: r"r8_[A-Za-z0-9]{37,}" },
    Rule { id: "notion-token", pattern: r"ntn_[A-Za-z0-9]{20,}" },
    Rule { id: "groq-key", pattern: r"gsk_[A-Za-z0-9]{20,}" },
    Rule { id: "xai-key", pattern: r"xai-[A-Za-z0-9]{20,}" },
    // Telegram: digits, a colon, then the token ("123456:ABC-DEF…" in its
    // docs), also after `bot` in an API URL.
    Rule { id: "telegram-bot-token", pattern: r"[0-9]{5,}:[A-Za-z0-9_-]{30,}" },
    // age (C2SP): Bech32 with HRP AGE-SECRET-KEY- or AGE-SECRET-KEY-PQ-,
    // all upper case or all lower case.
    Rule { id: "age-secret-key", pattern: r"(?:AGE-SECRET-KEY-(?:PQ-)?1[0-9A-Z]{20,}|age-secret-key-(?:pq-)?1[0-9a-z]{20,})" },
    // RFC 7519 section 3 / RFC 7515 section 7.1: a JWS-compact JWT is three
    // base64url parts; a JSON header and payload both start `{"`, which is
    // `eyJ` in base64url.
    Rule { id: "jwt", pattern: r"eyJ[A-Za-z0-9_-]+\.eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]*" },
    // RFC 9110 section 11.6.2 (`Authorization: <scheme> <credentials>`),
    // Bearer (RFC 6750 b64token) and Basic (RFC 7617), and the `token` and
    // `Bot` schemes some vendors use; also with the name and the value in
    // quotes, as JSON, Python, and JavaScript write a header; as a name and
    // a value passed in quotes to a call (`Header.Set("Authorization",
    // "Bearer …")`) or in a Postman header (`"key": "Authorization",
    // "value": "Bearer …"`); in backticks; and with the `ApiKey` scheme
    // (Elasticsearch) and the `DPoP` scheme (RFC 9449 section 7.1).
    Rule { id: "authorization-header", pattern: r#"(?i)(?:proxy-)?authorization(?:["'`]?[ \t]*[:=]|["'`][ \t]*,\s*(?:["']?value["']?[ \t]*:)?)[ \t]*["'`]?(?:bearer|basic|token|bot|apikey|dpop)[ \t]+(?P<s>[A-Za-z0-9._~+/=-]+)"# },
    // A bare Bearer credential (`curl` echoes, logs): the word `Bearer` in
    // any letter case (RFC 9110 section 11.1: the scheme is case-insensitive)
    // after a word boundary, spaces or tabs, then an RFC 6750 section 2.1
    // `b64token` (letters, digits, `-._~+/`, then any `=`) of 20 or more
    // characters, this module's choice, so "bearer of bad news" stays. Only
    // the token goes; the word stays. Cost (pinned): any such run goes, so a
    // path, a dotted name or a hyphenated phrase of 20 or more characters
    // after the word is removed too.
    Rule { id: "bearer-token", pattern: r"\b(?i:bearer)[ \t]+(?P<s>[A-Za-z0-9._~+/-]{20,}=*)" },
    // RFC 3986 section 3.2.1: `scheme://user:password@host`; only the
    // password goes. A password holding an unencoded `@` or `/` (RFC 3986
    // says they must be percent-encoded) loses only its first part.
    Rule { id: "url-password", pattern: r"(?i)[a-z][a-z0-9+.-]*://[^\s:/?#@]*:(?P<s>[^\s/?#@]+)@" },
    // The module's own rule, not a vendor format: a name that holds a secret word,
    // then `=` (or `:=`, `?=`, `+=`), or `:` and a space, or `:` and a quoted
    // value, on the same line, then the value (bare, or in single or double
    // quotes). The name stays; the value goes. A bare value cannot start with
    // `=`, `>`, or `:`, so `token == x`, `Token => 1`, and `token::Comma` are
    // not assignments. It misses a bare value past a `,`, `;`, or space, a
    // quoted value past an escaped quote or a line break, triple quotes, and
    // a value inside a call such as `String::from("...")`.
    // A name whose only secret word is the plural `tokens` (no letter after
    // it) or `tokeniz…` is not a secret name (F-51.3c): `max_tokens: 4096`
    // and `tokenizer = …` stay; cost: `AUTH_TOKENS=…` keeps its value.
    // F-B11a adds five shell, flag and SQL forms that name a password; the
    // value goes and the words before it stay. Each source was read live on
    // 2026-12-23:
    // - a shell name in capitals ending in `_PASS` right before `=`
    //   (`export DB_PASS=…`; POSIX.1-2024 `export name[=word]`,
    //   https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html):
    //   not `pass` alone (`bypass`, `compass`), not another letter case, and
    //   not `: ` (10 Rust constants such as `FIRST_PASS: u32` in the cargo
    //   registry);
    // - `MYSQL_PWD=` (MySQL 8.4 manual, Environment Variables: "The default
    //   password when connecting to mysqld",
    //   https://dev.mysql.com/doc/refman/8.4/en/environment-variables.html),
    //   not `PWD=` (POSIX: the working folder) or another `_PWD`;
    // - `--password`, `--<words>-password` or `--passwd`, then spaces and the
    //   value (argparse: a long option's value is the next argument, or
    //   after `=`, https://docs.python.org/3/library/argparse.html; Docker's
    //   `login -p, --password`, https://docs.docker.com/reference/cli/docker/login/);
    //   `--password-stdin` and `--password=` are not this form, nor is a
    //   first word `no` (PostgreSQL's `-w, --no-password`: "Never issue a
    //   password prompt", https://www.postgresql.org/docs/current/app-pgdump.html,
    //   read live 2026-12-24); cost: a help line's placeholder word
    //   (`--password string`), and MySQL's `--password dbname`, where the
    //   next word is the database;
    // - `-p` and a space after `docker login` and only a user name flag or a
    //   registry (the same Docker page, read live 2026-12-24: "-p,
    //   --password … or `-` to read from stdin");
    // in these four, a bare value cannot start with `-`, `=`, `<`, `[`,
    // `{`, `$`, `\` or a backtick (another flag, `==`, a placeholder, a
    // variable);
    // - SQL `PASSWORD '…'` (PostgreSQL CREATE ROLE, `[ ENCRYPTED ] PASSWORD
    //   'password'`, https://www.postgresql.org/docs/current/sql-createrole.html)
    //   and `IDENTIFIED [WITH <plugin>] BY '…'` or `"…"` (MySQL 8.4 CREATE
    //   USER, https://dev.mysql.com/doc/refman/8.4/en/create-user.html), in
    //   any letter case, in quotes only, and not when the quoted text starts
    //   with a space (`'bad password ' + name`); missed: Oracle's unquoted
    //   `IDENTIFIED BY <password>` (https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/CREATE-USER.html),
    //   MySQL's `SET PASSWORD FOR … = '…'`, and a value holding a doubled
    //   `''`; cost: prose quoting a word after "identified by" or
    //   "password" (1 line of the cargo registry).
    // F-B11b adds four forms, each source read live on 2026-12-24, with a
    // name in `secret_name!`; the value goes and the rest stays:
    // - a value in backslash-escaped quotes after the name or its escaped
    //   closing quote (`{\"password\":\"…\"}`, JSON written inside a JSON
    //   string; RFC 8259 section 7, https://www.rfc-editor.org/rfc/rfc8259.html:
    //   a quotation mark inside a string is escaped), here and in the
    //   `_PASS`, `MYSQL_PWD`, `--password`, `docker login` and `IDENTIFIED
    //   BY` forms; a bare value cannot start with `\"`, so `\"\"` is not a
    //   value; cost (pinned): a bare value after an escaped name goes, as
    //   after a plain one (`\"token\": {`, 2 lines of the cargo registry);
    // - `=>` after a quoted name or a Ruby symbol (`:name`, not `::name`),
    //   then a quoted value (PHP: "comma-separated key => value pairs",
    //   https://www.php.net/manual/en/language.types.array.php; Ruby:
    //   `{:foo => 0}`, https://docs.ruby-lang.org/en/master/Hash.html); a
    //   bare name (`Token => 1`, Rust's `Error::Token => "…"` match arms,
    //   Perl's `password => '…'`) and a bare value (`=> $request->password`)
    //   stay; cost (pinned): a message under a secret name (a Laravel
    //   language file's `'password' => 'The provided password is …'`);
    // - an XML element named with a secret name, with or without a
    //   namespace prefix, and its text between the start-tag and the
    //   end-tag (XML 1.0 section 3.1, https://www.w3.org/TR/xml/), the spaces
    //   and line breaks around the text kept; missed: an element with
    //   attributes, CDATA, text starting `${` (taken for a placeholder) and a
    //   camel-case `…Key` name holding no secret word; cost (pinned): any
    //   text in such an element (`<secret>NAME</secret>`, 5 lines of the
    //   cargo registry; `<MinimumPasswordLength>14…`);
    // - .NET's `<add key="…" value="…"/>` with a secret name as the key
    //   (https://learn.microsoft.com/en-us/dotnet/framework/configure-apps/file-schema/appsettings/add-element-for-appsettings:
    //   `<add key="Key of custom setting" value="Value of custom setting" />`),
    //   `key` first, both in the same quotes; missed: `value` before `key`,
    //   a key holding `:`, and a camel-case `…Key` key.
    // A bare value no longer takes a YAML block header (`|`, `>-`, `|+2`,
    // …): on `main` it took the header and counted a redaction while the
    // block's lines were stored; `yaml-secret-block` reads the block. A
    // name glued to `.auth` or `-auth` before `= (` still takes `(` and a
    // bare user as its value; `python-auth-password` finds the password.
    // F-B11b's attack round (2026-12-25) changes five of these:
    // - an escaped value is read pair by pair (`escaped_value!`), so a quote
    //   escaped inside it (`\\\"`) is part of it; missed: a value escaped
    //   twice more, or with its quotes written `\u0022`;
    // - a `=>` value made only of Laravel validation rules joined by `|`
    //   (`'password' => 'required|string|min:8|confirmed'`, R1) stays, and
    //   is not counted (`LARAVEL_RULES`; checked in `redact_with`); cost: a
    //   value made of one listed name, `:` and anything (`'password' =>
    //   'in:…'`) stays too;
    // - a start-tag or end-tag may hold spaces before its `>`
    //   (`<password >…</password >`), and element text starting `{` (a JSX
    //   expression, `<TokenProvider>{children}</TokenProvider>`) stays;
    // - `key="…"` or `name="…"` with a secret name, then `value="…"` or the
    //   element's text up to the next tag, with an optional `<value>` start
    //   (.NET's `<setting name="…"><value>…</value></setting>`): Spring's
    //   `<property name="password" value="…"/>`, JPA's
    //   `<property name="javax.persistence.jdbc.password" value="…"/>`,
    //   Hibernate's `<property name="hibernate.connection.password">…`,
    //   `<entry key="password">…</entry>`, either quote on each attribute;
    //   between them only `xdt:…`, `serializeAs` and `type` attributes, so
    //   no attribute named with a secret word is passed over (F-51.3b); a
    //   value starting `{`, `${` or `<` stays (`{{ form.password }}`);
    //   missed: any other attribute between, and `value` before the name;
    // - a bare value after `|` and two digits or two signs (`password=|12`)
    //   goes, as on `main` (R3); `|2-` and `|-2` still stay.
    // F-B11b's senior review (2026-12-25) narrows the XML forms:
    // - element text is read only when the secret-named `key` or `name` is
    //   the first attribute of a `<property>`, `<prop>`, `<entry>`,
    //   `<setting>` or `<constructor-arg>` start-tag, with or without a
    //   namespace prefix, in any letter case (Spring, Hibernate, Java's
    //   properties XML, .NET settings, Log4j 2's `<Property>`); any other
    //   element's `key` or `name` takes only a `value=` attribute. So an
    //   Android string resource (`<string name="invalid_password">Password
    //   must be…</string>`,
    //   https://developer.android.com/guide/topics/resources/string-resource,
    //   read live 2026-12-25) and a .resx `<data name="…"><value>` stay, and
    //   a line of `key="token">` no longer nests a match in the one before
    //   it (B1, B2); missed: a secret-named element text in any other
    //   element;
    // - of the `xdt:` attributes only `Transform` and `Locator` are passed
    //   over, the two the XML-Document-Transform namespace defines
    //   (https://learn.microsoft.com/en-us/previous-versions/aspnet/dd465326(v=vs.110),
    //   read live 2026-12-25), so the comment above holds again (minor 1);
    // - a `=>` value that is one Eloquent cast type (`'password' =>
    //   'hashed'`, `LARAVEL_CASTS`) or that follows the plural name
    //   `passwords` (`'passwords' => 'users'`, a password broker) stays and
    //   is not counted (B2; checked in `redact_with`); cost: a password
    //   written as a cast name, or under the name `passwords`, stays.
    // F-B11e1 (2026-12-30) adds these, each source read live that day:
    // - SQL Server's Unicode string `N'…'` after a secret name and `=`
    //   (CREATE LOGIN, `PASSWORD = { 'password' | hashed_password HASHED }`,
    //   https://learn.microsoft.com/en-us/sql/t-sql/statements/create-login-transact-sql?view=sql-server-ver17;
    //   ALTER LOGIN's `OLD_PASSWORD = 'oldpassword'`,
    //   https://learn.microsoft.com/en-us/sql/t-sql/statements/alter-login-transact-sql?view=sql-server-ver17;
    //   "The `N` prefix must be uppercase",
    //   https://learn.microsoft.com/en-us/sql/t-sql/data-types/constants-transact-sql?view=sql-server-ver17):
    //   the text between the quotes goes and the `N` stays (L2; `main` took
    //   the `N` as a bare value and kept the text); an empty `N''` is as on
    //   `main`;
    // - the function form `PASSWORD('…')` or `OLD_PASSWORD('…')`, in single
    //   or double quotes (MariaDB SET PASSWORD: "the literal text of the
    //   password should be given",
    //   https://mariadb.com/docs/server/reference/sql-statements/account-management-sql-statements/set-password;
    //   CREATE USER's `{USING|AS} PASSWORD('password')`,
    //   https://mariadb.com/docs/server/reference/sql-statements/account-management-sql-statements/create-user):
    //   as the value after a secret name and `=` in any letter case
    //   (`SET PASSWORD = PASSWORD('…')`); the quoted text goes (L3). With
    //   the function's name in capitals it goes anywhere, under
    //   `sql-password` (below).
    // - the `--password` form takes one dash too, after a space or tab (so
    //   a diff's removed line `-password …` stays, as F-B16's locked test
    //   asks), and a name whose words
    //   are joined by `_`, by nothing or in camel case (L7: `-password`,
    //   `--db_password`, `--dbpassword`, `--adminPassword`; Go's flag
    //   package: "One or two dashes may be used; they are equivalent", and
    //   `-flag x  // non-boolean flags only`, https://pkg.go.dev/flag); a
    //   name that is `no` before the password word, with or without `-` or
    //   `_`, is still a switch (`--no-password`, `--nopassword`,
    //   `--noPassword`); cost, as for `--password`: a help line's type word
    //   (Go's usage, `  -password string`), the next word of prose that
    //   names the flag (`the -password option`), a first argument that is
    //   not the password (`networksetup -setpppoepassword <service>
    //   <password>` loses the service's name), a quoted variable
    //   (`-password "pass:${PW}"`, as `--password "$PW"` on `main`), and,
    //   as a name may join its words with nothing, the next word after a
    //   word glued to a single dash that ends in `password` or `passwd`
    //   (`mysql -ppassword app` loses `app` too; prose in this repository's
    //   docs, F-B11e1's corpus run); a value that starts with `(` (a
    //   PowerShell expression, `-Password (ConvertTo-SecureString …)`)
    //   after a flag `main` did not read (one dash, `_` or nothing between
    //   words, camel case), or with `/` after a single dash (dscl's
    //   `-passwd <user_path>`), is kept with no count
    //   (`not_a_flag_s_password`; F-B11e1's attack round, m1, and senior
    //   review, major 2);
    // - in the `--password`, `docker login -p`, `_PASS=` and `MYSQL_PWD=`
    //   forms, a bare value may start with a `\` before an ASCII
    //   punctuation character other than `$` (`\!…`, `\&…`; POSIX: "A
    //   <backslash> that is not quoted shall preserve the literal value of
    //   the following character",
    //   https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html;
    //   F-B11a's senior review). It still cannot start with `-` (the next
    //   flag; Python's argparse takes a value that starts with `-` as an
    //   option, https://docs.python.org/3/library/argparse.html; and
    //   Docker's `-p -` reads standard input), `=`, `<`, `[`, `{`, `$` or a
    //   backtick, and a `\` before anything else (a letter, a digit, a
    //   space, another `\`, a quote, a character outside ASCII: `\n`,
    //   `\\\"`) is not taken. F-B11e1's attack round (m5): nor is `\$`, as in
    //   `sh -c "tool --password \$DB_SECRET"` an outer shell's double quotes
    //   turn `\$` back into `$` and the inner shell reads a variable; cost: a
    //   password whose first character is a `$` written `\$` stays.
    // Each of these matches starts at the name, flag or command word before
    // its value, and no other match of this rule can start between them.
    // F-B11e1's other forms, which need no secret name before them (a
    // `_PASS` or `MYSQL_PWD` name after `$env:`, `ENV`, `setenv` or `set`,
    // `aws configure set`, and `PASSWORD('…')` in capitals), are rules of
    // their own (`shell-secret-setting`, `sql-password`), for speed: each
    // form makes this rule's automaton larger, and `regex` 1.13.1 reads a
    // match's groups with its bounded backtracker only when the match is at
    // most 2,097,152 bits / the automaton's states long (256 KiB, its
    // default; `regex-automata` 0.4.18, `nfa/thompson/backtrack.rs`), and
    // with the PikeVM, several times slower, when it is longer. This rule
    // has 2,056 states on `main`, so up to 1,020 bytes (2,097,152 / 2,056,
    // rounded down; measured); issue #247's `api_key=` lines are 1,001
    // bytes, and as branches here the new forms made them 1.3 times slower
    // (D-103 allows 1.15). F-B11e1's first state added 24 states here
    // (2,080, so up to 1,008 bytes), and `main`'s matches of 1,009 to 1,020
    // bytes (a 1 KB JWT in a callback URL's `access_token=`) cost 1.5 to 2
    // times `main` (F-B11e1's attack round, M3). Since that round the XML
    // element form reads its two secret names in ASCII letter case
    // (`secret_element_name!()`), which saves more states than F-B11e1
    // added, but for `ſ` in `secret`, `password` and `passwd` (second fix
    // round, item 2): 2,028 states, so up to 1,034 bytes (counted with
    // `regex-automata` 0.4.18's Thompson NFA; `main`'s 1,013-byte matches
    // now cost what 1,000-byte ones do, as a test checks). Cost: an
    // element whose name holds `ſ` anywhere but for an `s` of `secret`,
    // `password` or `passwd`, or holds the Kelvin sign `K`
    // (`<paſſphrase>…`, `<ſome_password>…`, `<api_Key>…`), keeps its
    // text, which `main` took (the senior review's finding 6); the other
    // forms still read them, as `main`'s locked tests ask.
    Rule {
        id: "secret-assignment",
        pattern: concat!(
            r#"(?i)"#, secret_name!(), r#"(?:\\?["'])?[ \t]*(?:(?:[:?+]?=[ \t]*|:[ \t]+|:)"#,
            r#"(?:(?:(?-u:(?:old_)?password)[ \t]*\([ \t]*)?(?:"(?P<s>[^"\n]+)"|(?-i:N)?'(?P<t>[^'\n]+)')|\\"(?P<a>"#, escaped_value!(), r#")\\""#,
            r#"|(?P<u>(?:[^\s"',;=>:|\\]|\\[^\s"',;]|\|(?:[^\s"',;+1-9-]|[-+1-9][^\s"',;+1-9-]|[1-9]{2}|[-+]{2}|[-+1-9]{2}[^\s"',;]))[^\s"',;]*)))"#,
            r#"|(?:(?:^|[^:A-Za-z0-9_]):|\\?["'])"#, secret_name!(), r#"(?:\\?["'])?[ \t]*=>[ \t]*"#,
            r#"(?:"(?P<b>[^"\n]+)"|'(?P<c>[^'\n]+)'|\\"(?P<d>"#, escaped_value!(), r#")\\")"#,
            r#"|(?:(?-i:(?:^|[^A-Za-z0-9_])[A-Z][A-Z0-9_]*_PASS=)"#,
            r#"|(?-i:(?:^|[^A-Za-z0-9_])MYSQL_PWD=)"#,
            r#"|(?:(?:^|[^A-Za-z0-9_-])--|[ \t]-)(?:[a-mo-z0-9][a-z0-9_-]*|n(?:[a-np-z0-9_-][a-z0-9_-]*)?|no[a-z0-9][a-z0-9_-]*)?passw(?:or)?d[ \t]+"#,
            r#"|(?-u:\b)docker[ \t]+login(?:[ \t]+(?-i:-u|--username)(?:[ \t]+|=)[^\s;&|]+|[ \t]+[^\s;&|-][^\s;&|]*)*[ \t]+(?-i:-p)[ \t]+)"#,
            r#"(?:"(?P<v>[^"\n]+)"|'(?P<w>[^'\n]+)'|\\"(?P<f>"#, escaped_value!(), r#")\\"|(?P<x>(?:[^\s"'<\[{$\\`=-]|\\[!#%&(-/:-@\[\]-`{-~])[^\s"']*))"#,
            r#"|(?-u:\b)password[ \t]+'(?P<y>[^'\s][^'\n]*)'"#,
            r#"|(?-u:\b)identified[ \t\r\n]+(?:with[ \t\r\n]+[A-Za-z0-9_'"`]+[ \t\r\n]+)?by[ \t\r\n]+(?:'(?P<z>[^'\s][^'\n]*)'|"(?P<q>[^"\s][^"\n]*)""#,
            r#"|\\"(?P<g>(?:[^"\\\s]|\\[^"\\\s]|\\\\(?:[^"\\\s]|\\[^\s]))(?:[^"\\\n]|\\[^"\\\n]|\\\\(?:[^"\\\n]|\\[^\n]))*)\\")"#,
            r#"|(?-u:\b)(?:key|name)[ \t]*=[ \t]*["']"#, secret_name!(), r#"["']"#,
            r#"(?:[ \t\r\n]+(?:xdt:(?:Transform|Locator)|serializeAs|type)[ \t]*=[ \t]*(?:"[^"'\n=:<>\\-]*"|'[^"'\n=:<>\\-]*'))*?"#,
            r#"[ \t\r\n]+value[ \t]*=[ \t]*(?:"(?P<h>(?:[^"\n{$<]|\$[^{"\n])[^"\n]*)"|'(?P<i>(?:[^'\n{$<]|\$[^{'\n])[^'\n]*)')"#,
            r#"|<(?:[A-Za-z][A-Za-z0-9_.-]*:)?(?:property|prop|entry|setting|constructor-arg)[ \t\r\n]+(?:key|name)[ \t]*=[ \t]*["']"#, secret_name!(), r#"["']"#,
            r#"(?:[ \t\r\n]+(?:xdt:(?:Transform|Locator)|serializeAs|type)[ \t]*=[ \t]*(?:"[^"'\n=:<>\\-]*"|'[^"'\n=:<>\\-]*'))*?"#,
            r#"[ \t\r\n]*>\s*(?:<value>\s*)?(?P<k>(?:[^<\s${]|\$[^{<])[^<]*?)\s*</"#,
            r#"|<(?:[A-Za-z][A-Za-z0-9_.-]*:)?"#, secret_element_name!(), r#"[ \t]*>\s*(?P<m>(?:[^<\s${]|\$[^{<])[^<]*?)\s*</(?:[A-Za-z][A-Za-z0-9_.-]*:)?"#, secret_element_name!(), r#"[ \t]*>"#,
        ),
    },
    // The module's own rule, not a vendor format (F-51.12): a name of
    // letters, digits, `_`, `.` and `-` that ends in `_key` or `-key`, in any
    // letter case, in the assignment forms of `secret-assignment`, then a
    // value of the shape `key_value!` states. A quoted value is the whole
    // value between its quotes, with any full stops before the closing
    // quote; a quoted value with any other character in it stays. A bare
    // value is the run of the value's characters, less full stops at its
    // end, and has no end condition: when it runs on past another character
    // (`:`, `@`, `%`, `(`), only the part before that character goes, and
    // when that part is too short or has no digit, the value stays whole.
    // Cost: a value of 16 or more characters with a digit goes even when it
    // is not a secret (a UUID, a dated path, `host_key=db01.example.com`).
    // F-B11b adds, each source read live on 2026-12-24: a camel-case name
    // ending in `Key` after one of the words `auth`, `sign`, `signing`,
    // `signature`, `encryption`, `decryption`, `hmac`, `master`, `shared`,
    // `account`, `subscription`, `service`, `server`, `admin`, `license`,
    // `licence` and `webhook`, in any letter case (`authKey`,
    // `webhookSigningKey`; this module's list), so `cacheKey`, `publicKey`,
    // `primaryKey` and type names such as `DefaultKey` stay; a value in
    // backslash-escaped quotes (RFC 8259 section 7); and Laravel's
    // `base64:` prefix (https://laravel.com/docs/12.x/encryption: "This
    // configuration value is driven by the `APP_KEY` environment variable",
    // set by `php artisan key:generate`), where the prefix stays and the
    // 16 or more base64 characters after it go. Cost (pinned): a type with a
    // digit after `:` (`MsV1_0DecryptDpapiMasterKey: MSV1_0_…`, 1 line of
    // the cargo registry). Missed: any other word before `Key`.
    // F-B11b's attack round (2026-12-25): a listed word counts only at the
    // name's start, after `_`, `.` or `-`, or written with a capital
    // (`appSigningKey`, `my_authKey`, `HMACKey`), not as the end of a longer
    // word (`designKey`, `observerKey`; R2, `key_name!`); and `=>`, then a
    // quoted value only (`'signing_key' => '…'`, `{ :hmac_key => "…" }`,
    // `'authKey' => '…'`). Missed: a lower-case listed word glued to the
    // word before it (`appsigningKey`).
    // F-B11b's senior review (2026-12-25, B1): `=>` is one more separator
    // of the rule's one branch, and the quoted, escaped-quoted and
    // `base64:` forms share one group each, so the rule holds two copies
    // of `key_value!` (F-51.12's had three; the attack round's had seven
    // and a second name, and cost 1.7 times F-51.12's on a line of nested
    // names). So a name needs no quote or symbol before `=>` (Perl's
    // `signing_key => '…'` goes too); cost: a value between two different
    // quotes (`"…'`) goes too.
    Rule {
        id: "key-assignment",
        pattern: concat!(
            key_name!(), r#"(?:\\?["'])?[ \t]*(?:(?:[:?+]?=[ \t]*|:[ \t]+|:|=>[ \t]*)"#,
            r#"(?:(?:\\?["'])?base64:(?P<b>[A-Za-z0-9+/]{16,}={0,2})|\\?["'](?P<s>"#, key_value!(), r#"\.*)\\?["'])"#,
            r#"|(?:[:?+]?=[ \t]*|:[ \t]+|:)(?P<u>"#, key_value!(), r#"))"#,
        ),
    },
    // F-B11a: curl's `-u`, `--user`, `-U` and `--proxy-user <user:password>`
    // (curl man page, curl 8.25.0, https://curl.se/docs/manpage.html, read
    // live 2026-12-23: "The username and passwords are split up on the first
    // colon"; a short option's value may follow with or without a space, a
    // long one's after a space or, since 8.16.0, `=`), anywhere after the
    // word `curl` on the same line or on lines joined by a backslash; only
    // the password goes. The word is needed: `-u` is a user id elsewhere
    // (`docker run -u 1000:1000`). A rule of its own, not a branch of
    // `url-password`: its match runs from `curl`, and a rule searches again
    // from the secret on (F-51.3b), so a URL's password between `curl` and
    // `-u` would be skipped. The user and the password may be quoted together
    // or apart (`admin:'…'`, `'admin':'…'`; attack round, 2026-12-24). A bare
    // password cannot start with `-`, `=`, `<`, `[`, `{`, `$`, `\` or a
    // backtick (a flag, a placeholder, a variable).
    // Missed: a second `-u` in the same command (the first match hides it),
    // `-u` in a bundle (`-su`), and an argument list (`["curl", "-u", …]`).
    // Cost: a `-u` with a colon after `curl` on the same line, for any
    // command (`curl … | docker run -u 1000:1000`).
    // F-B11b: the user and the password, or the password alone, may be in
    // backslash-escaped quotes (`-u \"admin:…\"`, `admin:\"…\"`), as a
    // command inside a JSON string writes them (RFC 8259 section 7, read
    // live 2026-12-24).
    // F-B11e1 (2026-12-30; F-B11a's senior review): a bare password may
    // start with `-` or `=` (after `user:`, nothing else can be meant), or
    // with a `\` before an ASCII punctuation character other than a quote,
    // a `\` or `$`, as `mysql-password`'s. That made 312 NFA states (309 on
    // `main`), so `regex` read this rule's groups with its bounded
    // backtracker only up to 6,721-byte matches (6,786 on `main`;
    // `secret-assignment`'s comment says why that matters). F-B11e1's fix
    // round: the user before `:` ends at an ASCII space, tab or line break,
    // not at any Unicode space, which saves more states than the value
    // start added: 305, so up to 6,875 bytes. Cost: none known (a user
    // name holding a Unicode space is now read whole).
    Rule {
        id: "curl-user-password",
        pattern: concat!(
            r#"(?i)(?-u:\b)curl(?-u:\b)(?:[^\n]|\\\r?\n)*?[ \t](?:-u[ \t]*|--(?:proxy-)?user(?:[ \t]+|=))"#,
            r#"(?:'[^':\n]*:(?P<s>[^'\n]+)'|"[^":\n]*:(?P<t>[^"\n]+)"|\\"[^"\\:\n]*:(?P<e>"#, escaped_value!(), r#")\\""#,
            r#"|(?:'[^'\n]*'|"[^"\n]*"|\\"[^"\\\n]*\\"|[^ \t\n\r\f\x0B'":]*):"#,
            r#"(?:'(?P<v>[^'\n]+)'|"(?P<w>[^"\n]+)"|\\"(?P<f>"#, escaped_value!(), r#")\\"|(?P<u>(?:[^\s'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])[^\s'"]*)))"#,
        ),
    },
    // F-B11a: `-p` and a password with no space after `mysql…` or
    // `mariadb…` (MySQL 8.4 manual, https://dev.mysql.com/doc/refman/8.4/en/connection-options.html,
    // and the MariaDB client page, https://mariadb.com/docs/server/clients-and-utilities/mariadb-client/mariadb-command-line-client,
    // both read live 2026-12-23: "there must be no space" / "you cannot have
    // a space"; `-p` with a space prompts, and the next word is the
    // database), on the same line or on lines joined by a backslash; only
    // the password goes. `-P` is the port, so `-p` is matched in lower case
    // only, and the name must be the command's program, as `-p` is a port
    // or a path flag elsewhere (`ssh -p 22`, `mkdir -p`, `docker run --name
    // mysql -p3306:3306`; attack round, 2026-12-24): at a line's start or
    // after a prompt or `set -x` trace mark (`$`, `%`, `#`, `>` or `+`, then
    // a space), `;`, `&`, `|`, `(`, a backtick, a double quote (F-B11b: a
    // command inside a JSON string or `ssh host "…"`) or `-c '`, then
    // after any of `sudo`, `exec`, `env`, `nohup` or `time` with their `-`
    // flags and `NAME=value`, and as a path's last part (after `docker`,
    // `podman` or `kubectl exec …`, `wrapped-mysql-password`'s since
    // F-B11e1's attack round); the search for `-p` ends at `;`, `&` or `|`
    // outside quotes. A rule of its own, for the reason
    // `curl-user-password` gives: a `secret-assignment` value between the
    // program and `-p` (`mysql -e "… IDENTIFIED BY '…'" -p…`) would be
    // skipped. A bare password cannot start as `curl-user-password`'s. Missed:
    // a second `-p` in the same command, an argument list, a flag's value
    // before the name (`sudo -u admin mysql`), and a name in capitals.
    // F-B11b: a password in backslash-escaped quotes (`-p\"…\"`, RFC 8259
    // section 7, read live 2026-12-24). Cost of the double quote: prose that
    // quotes `"mysql … -p"` before another double quote on the line loses
    // the text between the two quotes.
    // F-B11e1 (2026-12-30; F-B11a's senior review): a bare password may
    // now start with `-` or `=` (glued to
    // `-p`, it is the password: "there must be no space"), or with a `\`
    // before an ASCII punctuation character other than a quote, a `\` or
    // `$` (POSIX: "A
    // <backslash> that is not quoted shall preserve the literal value of
    // the following character",
    // https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html);
    // it still cannot start with `<`, `[`, `{`, `$` or a backtick (a
    // placeholder, a variable, a command's output), and a `\` before any
    // other character (`\n`, a quote escaped twice in a JSON string or in
    // code, `\\\"`, F-B11e2's) is not taken, nor `\$` (F-B11e1's attack
    // round, m5: in `sh -c "mysqldump -p\$MYSQL_PWD"` an outer shell's
    // double quotes turn `\$` back into `$`, and the inner shell reads a
    // variable; cost: a password whose first character is a `$` written
    // `\$` stays). Missed, on
    // `main` too (found by F-B11e1's property test): the search for `-p`
    // pairs quotes, so a stray quote on the line pairs with the quote after
    // a later command's `-p`, and the match runs on to a `-p` after that,
    // over the later command's password (`$ mysql -u root app "x$ mysqldump
    // -p"…" app $ mysqldump -p"…"` keeps the first `…`).
    // F-B11e1's attack round (2026-12-31): the program behind a wrapper is
    // `wrapped-mysql-password`'s (at the end of the list), `main`'s
    // `docker|podman|kubectl exec` form here included. As branches of this
    // rule, the wrappers' runs of words, unbounded, made a line of many
    // short commands cost a search to the line's end per command (300 KB
    // of `# ssh -x "mysql -p…" ` took about 3 s of CPU, and `main`'s `docker
    // exec` form did the same; M1), and their states lowered the length up
    // to which `regex` 1.13.1 reads this rule's groups with its bounded
    // backtracker, 2,097,152 bits / its NFA states (`secret-assignment`'s
    // comment says why that matters; M3). This rule is now `main`'s
    // without that form: 270 states (311 on `main`, 452 at F-B11e1's first
    // state), so matches up to 7,767 bytes (6,743 on `main`), counted with
    // `regex-automata` 0.4.18's Thompson NFA and measured. Missed, on `main`
    // too: a line of many commands with `sudo`'s flags glued to the next
    // word's quote (`-x"sudo -y"mysql -p…"`, 100 KB costs about 0.4 s) keeps
    // a search alive to the line's end per command, as the `sudo` flags'
    // run is not bounded (bounding it costs states; logged for a later
    // step).
    Rule {
        id: "mysql-password",
        pattern: concat!(
            r#"(?-i:(?:(?m:^)|[;&|`("]|[$%#>+][ \t]|[ \t]-c[ \t]+')[ \t]*"#,
            r#"(?:(?:sudo|exec|env|nohup|time)(?:[ \t]+-[^\s;&|]*)*[ \t]+|[A-Za-z_][A-Za-z0-9_]*=[^\s;&|]*[ \t]+)*"#,
            r#"(?:[^\s'";&|`(]*/)?(?:mysql[a-z]*|mariadb(?:-[a-z]+)?)(?:\.exe)?"#,
            r#"[ \t](?:(?:'[^'\n]*'|"[^"\n]*"|[^\n;&|]|\\\r?\n)*?[ \t])??-p)"#,
            r#"(?:'(?P<s>[^'\n]+)'|"(?P<t>[^"\n]+)"|\\"(?P<e>"#, escaped_value!(), r#")\\"|(?P<u>(?:[^\s'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])[^\s'"]*))"#,
        ),
    },
    // F-B11a: a `.netrc` entry's `password` token, after `machine <name>`, or
    // after `default` and a `login`, `account` or `port` token, with any of
    // those tokens between, across spaces, tabs or line breaks (FreeBSD
    // ftp(1), https://man.freebsd.org/cgi/man.cgi?query=ftp&sektion=1, and
    // https://everything.curl.dev/usingcurl/netrc.html, both read live
    // 2026-12-23: tokens are separated by spaces, tabs or new lines; curl
    // reads a value in double quotes, which may hold spaces); only the
    // password goes. The keywords are matched in lower case only, `machine`
    // or `default` must start a line (after spaces or tabs) or follow a
    // quote, so prose stays ("my machine login password expired"; attack
    // round, 2026-12-24), and `default` needs a token first, so "the default
    // password is" stays. A rule of its own, for the reason
    // `curl-user-password` gives: a token that is itself a
    // `secret-assignment` (`login api_key=…`) would be skipped. A bare value
    // is any run of characters (curl's page above), so it may start with a
    // symbol (attack round), except `$` and a name in capitals or `${`,
    // taken for a shell variable a script writes in, and `[R`, so
    // `[REDACTED]` is not matched again; a lone `$`, `[` or `\` is not a
    // value. Missed: a value holding `\"`, a `macdef` body, and a second
    // entry on the same line. F-B11b: a whole value in backslash-escaped
    // quotes (`password \"…\"`, an entry inside a JSON string; RFC 8259
    // section 7, read live 2026-12-24).
    Rule {
        id: "netrc-password",
        pattern: concat!(
            r#"(?-i:(?:(?m:^)[ \t]*|["'])(?:machine[ \t\r\n]+[^ \t\r\n]+(?:[ \t\r\n]+(?:login|account|port)[ \t\r\n]+[^ \t\r\n]+)*"#,
            r#"|default(?:[ \t\r\n]+(?:login|account|port)[ \t\r\n]+[^ \t\r\n]+)+)[ \t\r\n]+password[ \t\r\n]+)"#,
            r#"(?:"(?P<s>[^"\n]+)"|'(?P<t>[^'\n]+)'|\\"(?P<e>"#, escaped_value!(), r#")\\"|(?P<u>(?:[^\s'"$\[\\]|\\[^\s'"]|\[[^R\s'"]|\$[^\s'"{A-Z_]"#,
            r#"|\$[A-Z_][A-Z0-9_]*[^A-Z0-9_\s'"])[^\s'"]*))"#,
        ),
    },
    // F-B11b: a user and password pair for Python requests, `auth=(user,
    // password)`, `HTTPBasicAuth(user, password)` or `HTTPDigestAuth(…)`
    // (requests 2.34.2, https://requests.readthedocs.io/en/latest/user/authentication/,
    // read live 2026-12-24: "HTTP Basic Auth is so common that Requests
    // provides a handy shorthand for using it: … auth=('user', 'pass')"),
    // across line breaks and with a comma after the password; the user is
    // quoted (no space, `=`, `:` or `\`) or a name; only a quoted password
    // goes. A rule of its own, not a branch of `secret-assignment`: its
    // match starts at `auth`, and a secret name glued before it
    // (`credentials.auth = (…`) is a `secret-assignment` whose value starts
    // at `(`, so the search after that match (F-51.3b) would skip this one.
    // Missed: a password in a variable or an f-string, `HTTPProxyAuth`,
    // and a tuple of more than two. Cost: the second member of any such
    // pair after `auth = (`, in any language. F-B11b's attack round
    // (2026-12-25) adds `BasicAuth(` and `DigestAuth(` with no `HTTP` (httpx,
    // https://www.python-httpx.org/advanced/authentication/: `httpx.BasicAuth(
    // username=…, password=…)` and `httpx.DigestAuth(…)`, whose keyword form
    // `secret-assignment` takes; aiohttp 3.14.5,
    // https://docs.aiohttp.org/en/stable/client_reference.html:
    // `aiohttp.BasicAuth(login, password='', encoding='latin1')`; both read
    // live 2026-12-25), a user that is a call or a subscript
    // (`os.environ["USER"]`, `get_user()`) or a quoted user with a space,
    // and a raw string password (`r'…'`). Missed still: a `# comment`
    // inside the pair.
    Rule {
        id: "python-auth-password",
        pattern: concat!(
            r#"(?i)(?:(?-u:\b)auth[ \t]*=[ \t]*\(|(?-u:\b)(?-i:(?:HTTP)?(?:Basic|Digest)Auth)\()\s*"#,
            r#"(?:"[^"\n=:\\]*"|'[^'\n=:\\]*'|[A-Za-z_][A-Za-z0-9_.]*(?:\[[^\]\n=()\\]*\]|\([^()\n=\\]*\))?)"#,
            r#"\s*,\s*(?:r?"(?P<s>[^"\n]+)"|r?'(?P<t>[^'\n]+)')\s*,?\s*\)"#,
        ),
    },
    // F-B11b: a YAML block scalar under a secret name (YAML 1.2.2,
    // https://yaml.org/spec/1.2.2/, read live 2026-12-24; section 8.1:
    // "Block scalars are controlled by a few indicators given in a header
    // preceding the content itself": `|` literal or `>` folded, then an
    // indentation and a chomping indicator in either order), with up to two
    // tags or anchors before the header (section 6.9) and a comment after
    // it. The block's lines go, from the first character of its first line
    // to the end of its last line; the name, the header and each line's
    // indent stay. A block line is indented further than the name (section
    // 6.1: "Each node must be indented further than its parent node"), and
    // blank lines inside the block are part of it. `- ` before the name (a
    // sequence entry) counts as indent. One branch for each column of the
    // name, 0 to 15, as the `regex` crate has no back-references. A rule of
    // its own, not a branch of `secret-assignment`: its match starts a line
    // before its secret, and the search after it (F-51.3b) would skip a
    // `secret-assignment` value in the header's comment. `secret-assignment`
    // still takes a tag (`password: !!str |`) as a value, as on `main`.
    // Missed: a name at column 16 or more (not counted either, unlike on
    // `main`), a name in quotes holding a space, a `-` with more than one
    // space after it or a nested `- -`, a block written with `\n` escapes
    // in a quoted string, and a `key-assignment` name (`signing_key: |`).
    // Cost: a block under a secret name that is not a secret (a description,
    // a certificate) goes whole.
    // F-B11b's attack round (2026-12-25): the rule is searched from header
    // lines only (`YamlSearch`, S1: a megabyte of such headers cost the
    // first build 7.6 to 9.2 seconds as a tool result). Two more forms read
    // a block whose lines carry a tool's prefix, the header's and each block
    // line's alike: a diff's `-`, `+` or space, tried first (L1; through the
    // space it also reads a name at column 16), and `cat -n`'s number and
    // tab or `grep -n`'s `file:12:` and `file-13-` (no space in the file
    // name).
    // Missed still: a name at column 17 or more (the space form reaches 16),
    // a block indented with tabs, and grep's prefix when the file name holds
    // a space. Cost: after a header with no block line, a following line
    // that a prefix form reads as indented (`- x`, `12: x`) goes as its
    // block.
    Rule {
        id: "yaml-secret-block",
        pattern: YAML_SECRET_BLOCK,
    },
    // F-B11c: a private key's PEM text written in base64, as a kubeconfig's
    // `client-key-data` ("ClientKeyData contains PEM-encoded data from a
    // client key file for TLS", https://kubernetes.io/docs/reference/config-api/kubeconfig.v1/,
    // read live 2026-12-27) and a TLS Secret's `tls.key` ("the `data` field
    // to provide the base64 encoded certificate and private key",
    // https://kubernetes.io/docs/concepts/configuration/secret/, read live
    // 2026-12-27) hold it. Base64 writes a byte one of three ways, by its
    // offset in the decoded text divided by 3, so the rule reads the base64
    // of `-----BEGIN ` in all three (`LS0tLS1CRUdJTi`, `0tLS0tQkVHSU4g`,
    // `tLS0tLUJFR0lOI`: a key after other text, as `openssl ecparam -genkey`
    // writes 71 bytes of EC PARAMETERS first, or after a line break or a
    // certificate) and, within 40 characters, that of `PRIVATE KEY` in all
    // three (`UFJJVkFURSBLRV`, `BSSVZBVEUgS0VZ`, `QUklWQVRFIEtFW`), so every
    // label `pem-private-key` takes is read and a certificate or a public
    // key is not. The text before the key stays, with the one character
    // that mixes its last byte with the key's first; from there the whole
    // run goes. A tool that wraps base64 (GNU `base64` at 76 columns,
    // `openssl base64` at 64) can break a line anywhere in the run, inside
    // the base64 of the BEGIN line too when other text comes first, so the
    // rule reads a copy of the text in which a wrapped run is one line
    // (`Unwrapped`, senior review B1, 2026-12-27): a line break is left
    // out when the character before it is a base64 character and the next
    // line holds only 16 or more base64 characters, after spaces or tabs,
    // then up to two `=`. The pattern's last group reads the same lines
    // when the pattern runs alone, and in the copy a line after one that
    // ends in `=`; it ends a line at a `\r` as the copy does, so both end a
    // match at the same byte. A rule of its own, not a branch of
    // `pem-private-key`, whose key lines F-B8's block marks read. Missed: a
    // key in DER form (`MII…`) or in base64 of base64; a last wrapped line
    // shorter than 16 characters (it lies in the END line's base64); every
    // line after the first when the wrapped lines hold anything but base64
    // after leading spaces or tabs (a `> ` quote, `cat -n`'s number, a
    // trailing space, blank lines between them), wherever the breaks fall
    // (senior review round 2, m8); and all of the key when a break falls in
    // the BEGIN line's base64 and the lines are such lines, start with a
    // diff's `+` (a base64 character, so those lines are joined, but it
    // splits the BEGIN line's base64), hold fewer than 16 characters, or
    // are joined by `\n` inside one quoted string
    // (`f_b11c_review_a_wrapped_key_behind_a_line_prefix_or_in_short_lines_is_missed`).
    // `main` stores all of these whole.
    // Cost: a line of 16 or more letters and digits right after such a run
    // goes with it, after a line that ends in `=` too.
    Rule {
        id: "base64-private-key",
        pattern: r"(?:LS0tLS1CRUdJTi|0tLS0tQkVHSU4g|tLS0tLUJFR0lOI)[A-Za-z0-9+/]{0,40}?(?:UFJJVkFURSBLRV|BSSVZBVEUgS0VZ|QUklWQVRFIEtFW)[A-Za-z0-9+/]*={0,2}(?:\r?\n[ \t]*[A-Za-z0-9+/]{16,}={0,2}(?mR:$))*",
    },
    // F-B11c: the signature of an Azure shared access signature, `sig=`
    // ("The signature is a hash-based message authentication code (HMAC)
    // that you compute over the string-to-sign and key by using the SHA256
    // algorithm, and then encode by using Base64 encoding",
    // https://learn.microsoft.com/en-us/rest/api/storageservices/create-service-sas,
    // read live 2026-12-27): a SHA-256 HMAC is 32 bytes, so its base64 is 43
    // characters and one `=`, here with `+`, `/` and `=` written as URL
    // escapes or not. The name comes at a word edge or after `\u0026`, as Go's
    // JSON encoder writes `&` ("escape &, <, and > to \u0026, \u003c, and
    // \u003e", https://pkg.go.dev/encoding/json, read live 2026-12-27, and
    // `SetEscapeHTML` in src/encoding/json/stream.go at golang/go
    // 9affd0ffedd88def8409d99a04ac54a53fec1dc1, read 2026-12-27) in
    // Terraform state and kubectl output, where no word edge comes before
    // `sig`. The name `sig` stays. Not taken: a `sig=` value of any other
    // length or alphabet (a hex digest, a short id), which other URLs
    // carry. Cost: any other service's base64 SHA-256 HMAC under `sig=`
    // goes too.
    Rule {
        id: "azure-sas-signature",
        pattern: r"(?:(?-u:\b)|\\u0026)sig=(?P<s>(?:[A-Za-z0-9+/]|%2[BbFf]){43}(?:=|%3[Dd]))",
    },
    // F-B11c: a Docker `config.json` `auth` value. With no credential store,
    // "Docker stores credentials in the `config.json` file in a
    // base64-encoded format" (https://docs.docker.com/reference/cli/docker/login/,
    // read live 2026-12-27); the CLI writes `base64(user + ":" + password)`
    // (`encodeAuth` in cli/config/configfile/file.go at docker/cli
    // ede7277a0524e07dde456de2366776e3cdcb31eb, read 2026-12-27), and the
    // Kubernetes Secret page warns it "is obscured but not secret". The
    // JSON member `"auth"` with a base64 value, its quotes escaped or not;
    // the value goes only when it decodes to text with a `:` and no control
    // character but a line break or a tab (`user_and_password`, checked in
    // `redact_with`), so `"auth": "none"` stays and is not counted. A line
    // break or tab is allowed for a Google Artifact Registry login whose
    // user is `_json_key` and whose password is the service account's key
    // file "as it was provided when you created the file"
    // (https://docs.cloud.google.com/artifact-registry/docs/docker/authentication,
    // read live 2026-12-27). Missed: npm's `_auth`, an `identitytoken`, the
    // YAML form, a Python `repr` (single quotes), and the members of a
    // structured tool result (the recorder hands this function the value
    // alone).
    Rule {
        id: "docker-config-auth",
        pattern: r#"\\?"auth\\?"[ \t]*:[ \t]*\\?"(?P<s>[A-Za-z0-9+/]{4,}={0,2})\\?""#,
    },
    // F-B11c: a session cookie under a web framework's default name, in a
    // `Cookie:` or `Set-Cookie:` header, a URL or anywhere else: Django's
    // `sessionid` (`SESSION_COOKIE_NAME` in django/conf/global_settings.py at
    // django/django bb4be85f88aa6535bcebf2cf2f7ea5661d8b45b5, read
    // 2026-12-27), PHP's `PHPSESSID` (https://www.php.net/manual/en/session.configuration.php,
    // read live 2026-12-27), the Jakarta Servlet `JSESSIONID` cookie and
    // `jsessionid` URL parameter (https://jakarta.ee/specifications/servlet/6.1/jakarta-servlet-spec-6.1,
    // read live 2026-12-27), ASP.NET's `ASP.NET_SessionId`
    // (https://learn.microsoft.com/en-us/dotnet/api/system.web.configuration.sessionstatesection.cookiename,
    // read live 2026-12-27), express-session's `connect.sid` (its README at
    // expressjs/session 0c0badc3596a839dfabc7f651eb312e7edd6be9f, read
    // 2026-12-27), Laravel's `laravel_session` and `laravel-session`
    // (config/session.php, branch 10.x and laravel/laravel
    // a61022aaf79c999f26d5e3054ec5cd59d7cce6a2, read 2026-12-27), Rails'
    // `_<app>_session` (railties' configuration.rb at rails/rails
    // c77b079c0b7480fa662e6afbffa124ed39c0730e, read 2026-12-27), ASP.NET
    // Core's `.AspNetCore.Session` (https://learn.microsoft.com/en-us/aspnet/core/fundamentals/app-state,
    // read live 2026-12-27; `SessionDefaults.CookieName`) and its cookie
    // authentication's `.AspNetCore.Cookies`, which a long value splits
    // into `.AspNetCore.CookiesC1`, `C2`, … (`CookiePrefix` and
    // `AuthenticationScheme` in CookieAuthenticationDefaults.cs,
    // PostConfigureCookieAuthenticationOptions.cs and `ChunkKeySuffix` in
    // ChunkingCookieManager.cs, all at dotnet/aspnetcore
    // 62f6ef6d113884f6d3362c15f1270e97d99f4667, read 2026-12-27), and
    // CodeIgniter's `ci_session` (https://codeigniter.com/user_guide/libraries/sessions.html,
    // read live 2026-12-27; app/Config/Session.php at
    // codeigniter4/CodeIgniter4 ae4a23e6093f0384f265f2af3b60635e07563f22,
    // read 2026-12-27). Names in any letter case. The value is 16 or more cookie characters (RFC 6265
    // section 4.1.1, https://www.rfc-editor.org/rfc/rfc6265.html, read live
    // 2026-12-27, less `?`, `&`, quotes and brackets) with a digit in it
    // (checked in `redact_with`): `sessionid=request.session.session_key`
    // stays and is not counted. The name stays. Not taken: `session`,
    // `session_id`, `sid` and other names, which name many things that are
    // not cookies; a Laravel cookie named after its app; other
    // `.AspNetCore.` cookies (ASP.NET Core Identity's
    // `.AspNetCore.Identity.Application` among them); a quoted value; a
    // name and value in a cookie jar's tab-separated line, a JSON or
    // Python name and value (a browser state file, a `cookies={…}` dict)
    // or a HAR entry; and a value right before a `(` (`PHPSESSID=…(expired)`),
    // which `redact_with` keeps as a call (senior review m3) though RFC 6265
    // allows `(` in a value (`cookie-octet` holds %x23-2B; read live
    // 2026-12-28; senior review round 2, n2).
    Rule {
        id: "session-cookie",
        pattern: r"(?:(?-u:\b)(?i:sessionid|phpsessid|jsessionid|asp\.net_sessionid|connect\.sid|laravel[_-]session|ci_session|_[a-z0-9_]*_session)|\.(?i:aspnetcore\.(?:session|cookies(?:c[0-9]+)?)))=(?P<s>[A-Za-z0-9!#$%*+./:=@^_|~-]{16,})",
    },
    // F-B11c: a JSON Web Key's private members, `d`, `p`, `q`, `dp`, `dq`,
    // `qi` (RSA and EC, https://www.rfc-editor.org/rfc/rfc7518.html, read
    // live 2026-12-27; OKP, https://www.rfc-editor.org/rfc/rfc8037.html,
    // read live 2026-12-27: "The parameter "d" MUST be present for private
    // keys") and a symmetric key's `k` (RFC 7518 section 6.4), each a
    // base64url string of 16 or more characters, when a `"kty"` member
    // ("identifies the cryptographic algorithm family",
    // https://www.rfc-editor.org/rfc/rfc7517.html, read live 2026-12-27) is
    // in the same object: in the text between the same two braces, before or
    // after them, quotes escaped or not (a match starts at the quote, not at
    // a backslash before it: with that backslash optional, every escaped
    // quote of a text started a search, and a run of them cost several times
    // as much). One match takes every such member on one side of `"kty"`,
    // from the first value to the last (so a public member between two
    // private ones on the same side, as `n` in
    // `{"kty":"RSA","d":…,"n":…,"p":…}`, goes too; a key with its members
    // sorted by name keeps `e` and `n`, which `"kty"` stands between), as the
    // search after a match (F-51.3b) would skip the others. Missed: a JWK
    // written with unquoted names (a JavaScript object) or as YAML, the `oth`
    // members of a multi-prime RSA key (in braces of their own), a value in
    // base64 with `+`, `/` or `=`, a Python `repr` (single quotes), and the
    // members of a structured tool result (the recorder hands this function
    // the values alone). Cost: a `"d"`-named string of 16 or
    // more base64url characters inside an object that also has `"kty"`.
    Rule {
        id: "jwk-private-key",
        pattern: concat!(
            r#""(?:d|p|q|dp|dq|qi|k)\\?"[ \t\r\n]*:[ \t\r\n]*\\?"(?P<s>[A-Za-z0-9_-]{16,}"#,
            r#"(?:\\?"[^{}]*?\\?"(?:d|p|q|dp|dq|qi|k)\\?"[ \t\r\n]*:[ \t\r\n]*\\?"[A-Za-z0-9_-]{16,})*)"#,
            r#"\\?"[^{}]*?\\?"kty\\?"[ \t\r\n]*:"#,
            r#"|"kty\\?"[ \t\r\n]*:[^{}]*?\\?"(?:d|p|q|dp|dq|qi|k)\\?"[ \t\r\n]*:[ \t\r\n]*\\?"(?P<t>[A-Za-z0-9_-]{16,}"#,
            r#"(?:\\?"[^{}]*?\\?"(?:d|p|q|dp|dq|qi|k)\\?"[ \t\r\n]*:[ \t\r\n]*\\?"[A-Za-z0-9_-]{16,})*)\\?""#,
        ),
    },
    // F-B11c: an AWS secret access key beside its access key id, as the
    // console's `.csv` file holds them ("The `.csv` file must contain the
    // following headers": User Name, Access key ID, Secret access key,
    // https://docs.aws.amazon.com/cli/latest/userguide/cli-authentication-user.html,
    // read live 2026-12-27): the id (`AKIA` or `ASIA` and 16 more), then a
    // `,`, `;`, tab, `|` or `:` (s3fs's password file is
    // `ACCESS_KEY_ID:SECRET_ACCESS_KEY`, its README at
    // https://raw.githubusercontent.com/s3fs-fuse/s3fs-fuse/master/README.md,
    // read live 2026-12-27), or one ISO 8601 time or one 13-digit count of
    // milliseconds since 1970 between tabs or spaces,
    // then 40 characters of letters, digits, `/` and `+` (the example
    // secret on https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_access-keys.html,
    // read live 2026-12-27, is 40 such characters) that no such character
    // or `=` follows. The time is for the AWS CLI's text output: "The
    // columns are sorted alphabetically by the corresponding key names of
    // the underlying JSON object" (https://docs.aws.amazon.com/cli/latest/userguide/cli-usage-output-format.html,
    // read live 2026-12-27; `sorted(item_dict.items())` in awscli/text.py at
    // aws/aws-cli 2c1e118978d07f4fa9ac5306cad9f29c907df6f3, read
    // 2026-12-27), so `iam create-access-key` writes `AccessKeyId`,
    // `CreateDate`, `SecretAccessKey`, and `sts assume-role` writes
    // `AccessKeyId`, `Expiration`, `SecretAccessKey`, and `sso
    // get-role-credentials` writes `accessKeyId`, `expiration` ("Type:
    // Long", https://docs.aws.amazon.com/singlesignon/latest/PortalAPIReference/API_RoleCredentials.html,
    // read live 2026-12-28; botocore's SSO fetcher divides it by 1000 to get
    // seconds, botocore/credentials.py at
    // boto/botocore 90ffd2092716bd2792a7eceb0dedfb59af833496, read
    // 2026-12-28), `secretAccessKey` (senior review m1). `aws-access-key-id`
    // still takes the id. A rule of its own: its match starts at the id, 21
    // or more bytes before its secret. Missed: a secret with no id on its
    // line, as the CLI's table output writes the two on different rows (a
    // header line alone does not mark it), and an id and secret with other
    // text between them. Cost: an id followed by any other 40-character run
    // of that alphabet (a hex digest).
    Rule {
        id: "aws-secret-access-key",
        pattern: r#"(?-u:\b)(?:AKIA|ASIA)[A-Z0-9]{16}["']?(?:[ \t]*[,;\t|:][ \t]*|[ \t]+[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(?:\.[0-9]+)?(?:Z|[+-][0-9]{2}:?[0-9]{2})?[ \t]+|[ \t]+[0-9]{13}[ \t]+)["']?(?P<s>[A-Za-z0-9/+]{40})(?:[^A-Za-z0-9/+=]|\z)"#,
    },
    // F-B11c (from F-B11b's attack round): an ODBC connection string's
    // password, `…;PWD=<value>;` (`PWD` is "The password corresponding to
    // the user ID", and "attribute-keyword is not case-sensitive",
    // https://learn.microsoft.com/en-us/sql/odbc/reference/syntax/sqldriverconnect-function,
    // read live 2026-12-27): after a `;`, the value right after `=` (the
    // grammar's `attribute-keyword=attribute-value`; a value after a space
    // is prose, as `; PWD= is the working folder`), in braces (with `}}`
    // for a `}` inside), or bare up to the next `;`, quote or line end. A
    // bare value may not start with `$`, `/` or `~`, so a shell's
    // `;PWD=/srv` or `;PWD=$HOME` stays. Missed: a string that starts with
    // `PWD=` (no `;` before it), a value after a space (`PWD= <value>`),
    // and a value in single or double quotes (`;Pwd='…';`): ADO.NET says
    // "If a value contains the semicolon, Unicode control characters, or
    // leading or trailing white space, it must be enclosed in single or
    // double quotation marks"
    // (https://learn.microsoft.com/en-us/dotnet/framework/data/adonet/connection-strings,
    // read live 2026-12-28; senior review m2). Cost: any other `;pwd=`
    // setting, as a
    // shell's `; PWD=dir cmd` (the `dir cmd` goes). ADO.NET's `Password=`
    // was already taken by `secret-assignment`.
    Rule {
        id: "odbc-password",
        pattern: r#";[ \t]*(?i:pwd)[ \t]*=(?P<s>\{(?:[^}\n]|\}\})*\}|[^;\s'"{$/~][^;\r\n'"]*)"#,
    },
    // F-B11b's senior review, its minor 8, and F-51.8b's known leak: a
    // secret-named variable written as a name and a value (a Kubernetes
    // container's `env` list: `name`, then `value`, "the value of the
    // environment variable", https://kubernetes.io/docs/reference/kubernetes-api/core/pod-v1/,
    // read live 2026-12-27; an ECS task definition's `environment` has the
    // same members). YAML: `name: <secret name>` (after `- ` or not), then
    // `value: <value>` on the next line, the value quoted or bare (a bare
    // one may not start with `$`, `[`, `{` or a YAML indicator); JSON:
    // `"name": "<secret name>", "value": "<value>"`, quotes escaped or not,
    // across lines too. The names are `secret-assignment`'s (`secret_name!`)
    // in any letter case. A rule of its own: its match starts a line before
    // its secret. Missed: `value` written before `name`, another member
    // between them (SSM's `Name`, `Type`, `Value`), a block (`value: |`),
    // HCL's one-line `{ name = …, value = … }`, a YAML flow pair
    // (`- {name: …, value: …}`), YAML inside a JSON string with `\n`
    // escapes, and the pair as a structured tool result's members (the
    // recorder sees two strings; F-51.8b). Cost: a
    // secret-word name that holds no secret (`TOKEN_TTL`, as for
    // `secret-assignment`).
    Rule {
        id: "name-value-secret",
        pattern: concat!(
            r#"(?-u:\b)name:[ \t]*(?:"(?i:"#, secret_name!(), r#")"|'(?i:"#, secret_name!(), r#")'|(?i:"#, secret_name!(), r#"))[ \t]*\r?\n[ \t]*value:[ \t]*"#,
            r#"(?:"(?P<s>[^"\n]+)"|'(?P<t>[^'\n]+)'|(?P<u>[^\s"'<\[{$\\`|>&*!#%@][^\s"']*))"#,
            r#"|\\?"name\\?"[ \t\r\n]*:[ \t\r\n]*\\?"(?i:"#, secret_name!(), r#")\\?"[ \t\r\n]*,[ \t\r\n]*\\?"value\\?"[ \t\r\n]*:[ \t\r\n]*"#,
            r#"(?:"(?P<v>[^"\n]+)"|\\"(?P<a>"#, escaped_value!(), r#")\\")"#,
        ),
    },
    // F-B11d: an Atlassian API token (Jira, Confluence, Bitbucket Cloud).
    // Atlassian publishes no format; its page says only "We use a varied API
    // token length tokens rather than fixed length"
    // (https://support.atlassian.com/atlassian-account/docs/manage-api-tokens-for-your-atlassian-account/,
    // read live 2026-12-28). The prefix is a user's report on Atlassian's own
    // forum, not Atlassian's word: API tokens "(scoped and non-scoped) start
    // with 'ATATT3xFfGF0'"
    // (https://community.atlassian.com/forums/discussion/3093481/can-we-confirm-bitbuckets-token-prefixes,
    // read live 2026-12-28; a staff reply there, "API Token: ATAT", is
    // quoted elsewhere but was not in the page as read). Low confidence.
    // Every report shows 171 base64url characters, `=` and 8 capital hex
    // digits after that header. The rule takes `ATATT3x` (not `ATAT`, which
    // DNA text is full of) and 20 or more letters, digits, `_`, `-` and `=`
    // after it, this module's choice, so the header alone in a document
    // stays. When the run is followed by an `=` written `%3D` (a URL's
    // query) or `\u003d` (JSON that escapes HTML characters), in either
    // letter case, and 8 hex digits that end at a word edge, those go too
    // (F-B11d's attack round, A2); with a letter, digit or `_` right after
    // the 8, they stay, as before. No left edge, as for the other prefixes.
    // A rule of its own: no listed rule reads this vendor. Missed: a `+` or
    // `/` in a token ends the match there, and with fewer than 20 characters
    // before it the token stays whole, uncounted (no report shows one;
    // TruffleHog's Jira v2 detector takes both, but taking them would take a
    // `/path` or `+`-joined text glued after a token; attack round, A4); a
    // token split by a line break, a `\` continuation, a zero-width
    // character or a `/` loses only its first part, though counted (A1); a
    // token in base64 (A3); a Bitbucket access token (`ATCTT3x…`) or app
    // password (`ATBB…`); a token from before the prefix. Cost: a
    // placeholder of 20 or more such characters after `ATATT3x`, and a run
    // of them glued after a token, go.
    Rule { id: "atlassian-api-token", pattern: r"ATATT3x[A-Za-z0-9_=-]{20,}(?:(?:%3[Dd]|\\u003[Dd])[0-9A-Fa-f]{8}(?-u:\b))?" },
    // F-B11e1: MySQL's current password after `REPLACE` (MySQL 8.4 ALTER
    // USER, `IDENTIFIED BY 'auth_string' [REPLACE 'current_auth_string']`,
    // also after `IDENTIFIED WITH auth_plugin BY …` and `BY RANDOM
    // PASSWORD`, https://dev.mysql.com/doc/refman/8.4/en/alter-user.html;
    // SET PASSWORD, `= 'auth_string'` or `TO RANDOM` and then `[REPLACE
    // 'current_auth_string']`, https://dev.mysql.com/doc/refman/8.4/en/set-password.html;
    // both read live 2026-12-30: "REPLACE specifies the account current
    // password to be replaced, as a cleartext (unencrypted) string"), in
    // any letter case, across spaces, tabs and line breaks; only that
    // password goes (`secret-assignment` takes the new one). A rule of its
    // own, for the reason `curl-user-password` gives: its match runs from
    // `IDENTIFIED` or `SET` over the new password, which a
    // `secret-assignment` match starting at the same word takes, so as a
    // branch of that rule one of the two would be hidden. The quoted text
    // may not start with a space, as `IDENTIFIED BY`'s. `REPLACE` alone (a
    // statement, a function, prose) is not this form. Missed: a value
    // holding a doubled `''`. `SET PASSWORD FOR … = '…'`'s new password is
    // still F-B11a's stated miss of `secret-assignment`; this rule passes
    // over it to the `REPLACE` value.
    // Also the text of the function form `PASSWORD('…')` or
    // `OLD_PASSWORD('…')`, with the name in capitals, in single or double
    // quotes, anywhere (MariaDB SET PASSWORD: "the literal text of the
    // password should be given",
    // https://mariadb.com/docs/server/reference/sql-statements/account-management-sql-statements/set-password;
    // CREATE USER's `{USING|AS} PASSWORD('password')`,
    // https://mariadb.com/docs/server/reference/sql-statements/account-management-sql-statements/create-user;
    // L3): `SET PASSWORD FOR … = PASSWORD('…')`, `USING PASSWORD('…')`,
    // `SELECT PASSWORD('…')`. After a secret name and `=` the call goes in
    // any letter case under `secret-assignment`, so `SET PASSWORD =
    // PASSWORD('…')` is counted under both. A lower-case call elsewhere
    // stays, as code calls one (`Form::password('password')`, a prompt
    // library's `password('…')`); missed: MariaDB's `using password('…')`
    // in lower case. Not a branch of `secret-assignment`, for speed (that
    // rule's comment says why).
    // F-B11e1's attack round (2026-12-31): a quoted value passes over a
    // `\` and the character after it, as MySQL reads `\'` as a quote unless
    // `NO_BACKSLASH_ESCAPES` is on (MySQL 8.4 manual, section 11.1.1,
    // https://dev.mysql.com/doc/refman/8.4/en/string-literals.html, read
    // live 2026-12-31; m2); every value may also be in backslash-escaped
    // quotes (`PASSWORD(\"…\")`, `REPLACE \"…\"`, as a command's JSON output
    // writes them; RFC 8259 section 7; m3), as F-B11b's forms read them.
    // The account after `FOR` is at most four words without `=` or `;`
    // (`'app'@'%'`, `CURRENT_USER()`): read as any run of characters up to
    // `=` or `;`, it kept a search alive to the end of a line with neither,
    // so a line of `SET PASSWORD FOR x PASSWORD('…') ` again and again cost a
    // search to the line's end per match (300 KB took about 2.4 s of CPU;
    // M2). Missed: an account of more than four words. Still missed, as on
    // `main`: `secret-assignment`'s `IDENTIFIED BY` value ends at the first
    // quote, so the part of a new password after a `\'` stays.
    Rule {
        id: "sql-password",
        pattern: concat!(
            r#"(?i)(?-u:\b)(?:(?:identified[ \t\r\n]+(?:with[ \t\r\n]+[A-Za-z0-9_'"`]+[ \t\r\n]+)?by[ \t\r\n]+"#,
            r#"(?:'(?:[^'\\\n]|\\.)*'|"(?:[^"\\\n]|\\.)*"|\\"(?:"#, escaped_value!(), r#")\\"|random[ \t\r\n]+password)"#,
            r#"|set[ \t\r\n]+password(?:[ \t\r\n]+for[ \t\r\n]+[^\s=;]+(?:[ \t]+[^\s=;]+){0,3}?)?"#,
            r#"(?:[ \t\r\n]*=[ \t\r\n]*(?:'(?:[^'\\\n]|\\.)*'|"(?:[^"\\\n]|\\.)*"|\\"(?:"#, escaped_value!(), r#")\\")|[ \t\r\n]+to[ \t\r\n]+random))"#,
            r#"[ \t\r\n]+replace[ \t\r\n]+(?:'(?P<s>(?:[^'\\\s]|\\.)(?:[^'\\\n]|\\.)*)'|"(?P<t>(?:[^"\\\s]|\\.)(?:[^"\\\n]|\\.)*)"|\\"(?P<e>"#, escaped_value!(), r#")\\")"#,
            r#"|(?-i:(?:OLD_)?PASSWORD)[ \t]*\([ \t]*(?:'(?P<j>(?:[^'\\\n]|\\.)+)'|"(?P<l>(?:[^"\\\n]|\\.)+)"|\\"(?P<k>"#, escaped_value!(), r#")\\"))"#,
        ),
    },
    // F-B11e1: a secret set by a shell command, then its value, in quotes,
    // in backslash-escaped quotes or bare, as `secret-assignment`'s flag
    // forms read it (a bare value may not start with `-`, `=`, `<`, `[`,
    // `{`, `$` or a backtick, and may start with a `\` before an ASCII
    // punctuation character other than a quote, a `\` or `$`). Its forms:
    // - a `_PASS` or `MYSQL_PWD` name, in capitals, with a space instead of
    //   `=` (L8): after PowerShell's `$env:`, in any letter case, with a
    //   space or tab before or after `=` (`$Env:<variable-name> =
    //   "<new-value>"`,
    //   https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_environment_variables;
    //   with none, `secret-assignment`'s `_PASS=` and `MYSQL_PWD=` forms
    //   take it, as on `main`, counted once: F-B11e1's senior review,
    //   minor 4);
    //   and then a space and the value after Dockerfile's `ENV` at a line's
    //   start (`ENV <key> <value>`, https://docs.docker.com/reference/dockerfile/),
    //   csh's `setenv` (`setenv [name [value]]`, tcsh(1),
    //   https://man.freebsd.org/cgi/man.cgi?query=tcsh&sektion=1), and
    //   fish's `set` with one or more flags (`set -gx NAME VALUE`,
    //   https://fishshell.com/docs/current/cmds/set.html), none of them
    //   `-e`, `--erase`, `-q`, `--query`, `-S`, `--show`, `-n` or
    //   `--names`, alone or in a cluster (`-ge`), which erase, test or show
    //   names and set no value (the same page, read live 2026-12-31;
    //   F-B11e1's second fix round, item 3). Missed: a
    //   dotenv line's spaces around `=` (`DB_PASS = …`; python-dotenv:
    //   "Spaces before and after keys, equal signs, and values are
    //   ignored", https://github.com/theskumar/python-dotenv), which F-B11a
    //   keeps as a constant in code (`FIRST_PASS = 1`, a locked near miss);
    //   a secret-named name that is not a `_PASS` or `MYSQL_PWD` name after
    //   `ENV`, `setenv` or `set` and a space (`ENV MYSQL_ROOT_PASSWORD …`;
    //   its `=` forms are taken); a name not in capitals; Dockerfile's
    //   `env` in lower case; and fish's `set` with no flag;
    // - `aws configure set`, `--…` options with their values, and the name
    //   of an AWS secret (`aws_secret_access_key`, `aws_session_token`, or
    //   its older name `aws_security_token`, botocore's
    //   `SharedCredentialProvider`, botocore/credentials.py at
    //   `38c6ba6ff57c`, read with `gh api` 2026-12-30), which may hold a
    //   profile (`profile.dev.aws_secret_access_key`), then a space and the
    //   value (F-B11c's senior review, m4: `aws configure set varname value
    //   [--profile profile-name]`, AWS CLI 2.44.10,
    //   https://docs.aws.amazon.com/cli/latest/reference/configure/set.html);
    //   other settings (`region`, `output`) stay.
    // Not branches of `secret-assignment`, for speed (that rule's comment
    // says why); none needs a secret name before it. Each match starts at
    // the command word before its value, and no other match of this rule
    // can start between them.
    // F-B11e1's attack round (2026-12-31): after `ENV`, the value is the
    // rest of the line, as the legacy form takes it (`ENV ONE TWO=
    // THREE=world` sets `ONE` to `"TWO= THREE=world"`, Dockerfile
    // reference, read live 2026-12-31; m4); `$env:`, `setenv`, `set` and
    // `aws configure set` keep one word. `ENV` may also follow a written
    // `\n`, as a command's JSON output writes a Dockerfile (RFC 8259
    // section 7; m3), its value then ending at the next `\n`, `\"` or `"`,
    // or in `\"…\"`. In the other forms a bare value may not start with
    // `(`: fish's command substitution (`set -gx DB_PASS (pass show db)`)
    // or a PowerShell expression, not a password (m1). Missed: a value on
    // a continuation line (`ENV DB_PASS \` and the value on the next line).
    Rule {
        id: "shell-secret-setting",
        pattern: concat!(
            r#"(?:\$(?i:env):(?:[A-Z][A-Z0-9_]*_PASS|MYSQL_PWD)(?:[ \t]+=[ \t]*|=[ \t]+)"#,
            r#"|(?:(?-u:\b)setenv|(?-u:\b)set(?:[ \t]+-(?:[A-RT-Za-df-mo-pr-z]+|-(?:[a-df-mo-prt-z]|ex|no)[-A-Za-z]*))+)[ \t]+(?:[A-Z][A-Z0-9_]*_PASS|MYSQL_PWD)[ \t]+"#,
            r#"|(?-u:\b)aws[ \t]+configure[ \t]+set(?:[ \t]+--[a-z-]+(?:[ \t]+|=)[^\s;&|-][^\s;&|]*)*[ \t]+"#,
            r#"(?:[A-Za-z0-9_-]+\.)*aws_(?:secret_access_key|session_token|security_token)[ \t]+)"#,
            r#"(?:"(?P<v>[^"\n]+)"|'(?P<w>[^'\n]+)'|\\"(?P<f>"#, escaped_value!(), r#")\\"|(?P<x>(?:[^\s"'<\[{$\\`=(-]|\\[!#%&(-/:-@\[\]-`{-~])[^\s"']*))"#,
            r#"|(?m:^)[ \t]*ENV[ \t]+(?:[A-Z][A-Z0-9_]*_PASS|MYSQL_PWD)[ \t]+"#,
            r#"(?:"(?P<n>[^"\n]+)"|'(?P<o>[^'\n]+)'|(?P<r>(?:[^\s"'<\[{$\\`=-]|\\[!#%&(-/:-@\[\]-`{-~])[^\r\n]*))"#,
            r#"|\\n[ \t]*ENV[ \t]+(?:[A-Z][A-Z0-9_]*_PASS|MYSQL_PWD)[ \t]+"#,
            r#"(?:\\"(?P<e>"#, escaped_value!(), r#")\\"|'(?P<g>[^'\n]+)'|(?P<y>(?:[^\s"'<\[{$\\`=-]|\\[!#%&(-/:-@\[\]-`{-~])(?:[^\\"\r\n]|\\[^n\r\n])*))"#,
        ),
    },
    // F-B11e1's attack round (2026-12-31): `mysql-password`'s value glued
    // to `-p`, when the program follows a wrapper and its words, at a
    // command's start as `mysql-password` reads it (after `sudo`, `exec`,
    // `env`, `nohup`, `time` and `NAME=value`): `docker`, `docker-compose`,
    // `podman`, `kubectl`, `ssh` or `timeout`, any words, a word that is
    // not a flag (the container, image, service, pod, destination or
    // duration) or `--`, then the program, whose path's last folder, if
    // any, ends in `bin` or is `.` or `..`; or, as `main`'s `mysql-password`
    // read it, `docker`, `podman` or `kubectl`, `exec`, any words and the
    // program at any path (F-B11e1's third fix round, the senior review's
    // major 1). Each source read live on 2026-12-30 or 2026-12-31: `docker
    // container exec [OPTIONS] CONTAINER COMMAND [ARG...]`, alias `docker
    // exec`, https://docs.docker.com/reference/cli/docker/container/exec/;
    // `docker run [OPTIONS] IMAGE [COMMAND] [ARG...]`,
    // https://docs.docker.com/reference/cli/docker/container/run/; `docker
    // compose exec [OPTIONS] SERVICE COMMAND [ARGS...]`,
    // https://docs.docker.com/reference/cli/docker/compose/exec/, and
    // `docker compose run [OPTIONS] SERVICE [COMMAND] [ARGS...]`,
    // https://docs.docker.com/reference/cli/docker/compose/run/; `podman
    // run [options] image [command [arg …]]`,
    // https://docs.podman.io/en/latest/markdown/podman-run.1.html;
    // `kubectl run NAME --image=image … -- [COMMAND] [args...]`,
    // https://kubernetes.io/docs/reference/kubectl/generated/kubectl_run/;
    // ssh's `[destination] [command [argument ...]]`,
    // https://man.openbsd.org/ssh; and `timeout [option]… duration command
    // [arg]…`, GNU Coreutils,
    // https://www.gnu.org/software/coreutils/manual/html_node/timeout-invocation.html.
    // So `docker container exec` and `run`, `docker compose run`,
    // `docker-compose run`, `podman run` and `kubectl run … --` go too (the
    // attack round's m7). A rule of its own, not branches of
    // `mysql-password`: there, a wrapper's run of words kept a search
    // alive from the wrapper to the line's end while that rule found a
    // program glued to a quote inside it (`# ssh -x "mysql -p…" `, again
    // and again), so each match cost a search to the line's end (M1). Here
    // every match has a wrapper, a space and the program, and a search
    // alive from an earlier wrapper can take a later match's words as its
    // own, so it ends at the first match after it: the run needs no bound
    // (the attack round suggested 16 words; a bound unrolls into states).
    // Bounding it instead in `mysql-password` would have cost that rule's
    // states (M3). Its words, flags and `NAME=value` end at an ASCII
    // space, tab or line break, and so does a bare value, not at any
    // Unicode space; outside the `exec` form a path before the program
    // holds only ASCII letters, digits and `_.~/+@%${}:-`, and the word
    // before the program only printable ASCII: Unicode classes cost many
    // more states,
    // and with them this rule had 386, so `regex` read its groups with the
    // bounded backtracker only up to 5,433-byte matches, where `main`'s
    // `mysql-password` (311 states) read its `docker exec` form up to
    // 6,743, and 1 MB of 5,600-byte `docker exec … -e "…" -p…` lines cost
    // 0.17 s of CPU against `main`'s 0.03 s (F-B11e1's fix round). Now 309
    // states, so up to 6,786 bytes (`main`'s up to 6,743), counted with
    // `regex-automata` 0.4.18's Thompson NFA; the `exec` form's path is the
    // tail of its run of words, so it costs no class of its own, and each
    // word is read lazily, so the program after a `/` inside a word is
    // tried before the rest of the line (read whole first, a path word
    // cost 2.9 times a bare `mysql` on a long line; third fix round), and
    // so is each run of blanks, so the program after two blanks is tried
    // before it is read as one more word (read whole first, the match went
    // on to a later `mysql…` word and its `-p`, and the value stayed; the
    // senior review r2, finding A). Costs: a
    // value glued to `-p` runs on over a Unicode space (`-pabc` U+00A0
    // `def` loses `def` too); outside the `exec` form, a program whose path
    // holds any other character before its last `/` (a letter outside
    // ASCII, a space) stays, and so does one after a container, host,
    // image or duration word that holds a character outside printable
    // ASCII (`ssh dé1 mysql -p…`). Cost: a host or argument named `mysql…` after
    // another flag's value, with a port or value glued to a later `-p`
    // (`ssh -l root mysql -p2222`), loses it. Outside the `exec` form, a
    // path before the program is one whose last folder ends in `bin` or is
    // `.` or `..` (`/usr/bin/`, `./`, `../`; second fix round, item 1), so a
    // data folder (`ssh db1 find /var/lib/mysql … -print`) is not read as
    // one (m6); cost: a program in another folder (`timeout 10
    // /opt/mysql-8/mysql -p…`) stays, and a folder named `mysql…` given as
    // `./mysql` (`ssh db1 find ./mysql -perm 600`) loses the letters after
    // a later `-p`. After `docker|podman|kubectl exec`, as on `main`, any
    // path is a program's (`/opt/mysql-8/mysql`, `$HOME/mysql`, a folder
    // outside ASCII), so a data folder there (`docker exec db find
    // /var/lib/mysql -print`) loses the letters after `-p`, `main`'s cost;
    // so does one after `ssh exec` or `timeout exec`, which share the form
    // for its states. `docker container exec`, the compose forms and
    // `podman-compose` keep the path rule above.
    // The program's path may not start with `-`: that word is a flag (`ssh
    // build gcc -I/usr/include/mysql main.c -pthread` stays, as F-B11a's
    // near miss does with no wrapper). Missed: a remote command in quotes
    // (`ssh db1 'mysql -p…'`; in double quotes `mysql-password` takes it),
    // and the wrappers `nice`,
    // `flock`, `xargs` and `gcloud compute ssh` (logged for F-B11e2).
    Rule {
        id: "wrapped-mysql-password",
        pattern: concat!(
            r#"(?-i:(?:(?m:^)|[;&|`("]|[$%#>+][ \t]|[ \t]-c[ \t]+')[ \t]*"#,
            r#"(?:(?:sudo|exec|env|nohup|time)(?:[ \t]+-[^ \t\n\r\f\x0B;&|]*)*[ \t]+|[A-Za-z_][A-Za-z0-9_]*=[^ \t\n\r\f\x0B;&|]*[ \t]+)*"#,
            r#"(?:docker|podman|kubectl|ssh|timeout)(?:[ \t]+exec(?:[ \t]+?[^ \t\n\r\f\x0B;&|]*?)*?[ \t/]"#,
            r#"|(?:-compose)?(?:[ \t]+[^ \t\n\r\f\x0B;&|]+)*?[ \t]+(?:[!-%'-,.-:<-{}~][!-%'-:<-{}~]*|--)[ \t]+"#,
            r#"(?:(?:[A-Za-z0-9_.~/+@%${}:][A-Za-z0-9_.~/+@%${}:-]*)?(?:bin|\.)/)?)(?:mysql[a-z]*|mariadb(?:-[a-z]+)?)(?:\.exe)?"#,
            r#"[ \t](?:(?:'[^'\n]*'|"[^"\n]*"|[^\n;&|]|\\\r?\n)*?[ \t])??-p)"#,
            r#"(?:'(?P<s>[^'\n]+)'|"(?P<t>[^"\n]+)"|\\"(?P<e>"#, escaped_value!(), r#")\\"|(?P<u>(?:[^ \t\n\r\f\x0B'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])[^ \t\n\r\f\x0B'"]*))"#,
        ),
    },
];

/// Remove every format on the rule list from `text` (F-51.3, PRD FR-23),
/// except one glued inside an earlier match of the same rule that starts more
/// than `RESCAN_BYTES` (1,024) bytes before that match's end.
///
/// In this order: a text longer than `REDACT_SCAN_MAX_BYTES` is withheld
/// whole; every `<private>` ... `</private>` block is replaced by one space
/// (the tags are case-sensitive, and a `<private>` with no closing tag
/// removes everything after it); then every rule finds its matches in that
/// same text, the matched spans are merged where they overlap or touch, and
/// each merged span is replaced once by `REDACTED`. If the rules cannot be
/// compiled, the text is withheld. A text with no match comes back byte for
/// byte. The text is never cut: a caller that must shorten it does so after
/// this call, never before.
pub fn redact(text: &str) -> Redacted {
    static COMPILED: OnceLock<Option<Vec<(&'static str, Regex)>>> = OnceLock::new();
    redact_with(text, COMPILED.get_or_init(|| compile(RULES)).as_deref())
}

/// Compile a rule list; `None` when any pattern does not compile.
fn compile(rules: &[Rule]) -> Option<Vec<(&'static str, Regex)>> {
    rules
        .iter()
        .map(|rule| Regex::new(rule.pattern).ok().map(|regex| (rule.id, regex)))
        .collect()
}

/// `redact` with the compiled rules passed in, so a test can pass a list
/// that failed to compile.
fn redact_with(text: &str, rules: Option<&[(&'static str, Regex)]>) -> Redacted {
    if text.len() > REDACT_SCAN_MAX_BYTES {
        return Redacted::Withheld(Withheld::TooLarge);
    }
    let Some(rules) = rules else {
        return Redacted::Withheld(Withheld::ScanError);
    };
    let mut counts = Vec::new();
    let (text, private) = strip_private(text);
    if private > 0 {
        counts.push(("private-tag", private));
    }
    // Every rule reads the same text, so no rule's replacement can cut
    // another rule's secret in two: the spans are found first, merged where
    // they overlap or touch, and each merged span is replaced once.
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for (id, regex) in rules {
        // `base64-private-key` reads a copy of the text in which a wrapped
        // base64 run is one line (`Unwrapped`, senior review B1), and its
        // spans are put back in the text's places.
        let unwrapped = if *id == "base64-private-key" { Unwrapped::of(&text) } else { None };
        let text: &str = unwrapped.as_ref().map_or(&text, |copy| &copy.text);
        let mut found = 0;
        let (mut at, mut reach) = (0, 0);
        let mut counted_to = 0;
        let variant = first_value_variant(id);
        let mut own: Vec<(usize, usize)> = Vec::new();
        let mut later: Vec<(usize, usize)> = Vec::new();
        let mut past = 0;
        let mut last: Option<(usize, Option<Found>)> = None;
        // `yaml-secret-block` is searched from header lines only (S1);
        // `YamlSearch` finds what its regex finds.
        let yaml = if regex.as_str() == YAML_SECRET_BLOCK { YamlSearch::get() } else { None };
        while let Some(Found { whole, secret, resume, group }) = match yaml {
            Some(yaml) => yaml.find_at(text, at),
            None => Found::at(regex, text, at),
        } {
            // A `=>` value made only of Laravel validation rules is a rule
            // list, not a password (R1), and one cast type is a cast (B2);
            // the value under the plural `passwords` names a password broker
            // (Laravel's `config/auth.php`, `'passwords' => 'users'`). None
            // is removed or counted.
            let rule_list = *id == "secret-assignment"
                && matches!(group, "b" | "c" | "d")
                && (validation_rules(&text[secret.0..secret.1]) || cast(&text[secret.0..secret.1]) || brokers(&text[whole.0..secret.0]));
            // F-B11c: a session cookie's value with no digit is a name in
            // code (`sessionid=request.session.session_key`), one that a `(`
            // follows is a call (`_aws_session=boto3.session.Session(…)`,
            // senior review m3), and a Docker `auth` value that is not
            // base64 of `user:password` is not a credential. None is removed
            // or counted.
            // F-B11e1's attack round (m1): after a password flag, a bare
            // value that starts with `(` is an expression, and after a
            // single-dash flag one that starts with `/` is a path; neither
            // is removed or counted.
            let not_a_flag_s = *id == "secret-assignment" && group == "x" && not_a_flag_s_password(&text[whole.0..secret.0], &text[secret.0..secret.1]);
            let kept = rule_list
                || not_a_flag_s
                || (*id == "session-cookie" && (!text[secret.0..secret.1].bytes().any(|byte| byte.is_ascii_digit()) || text[secret.1..].starts_with('(')))
                || (*id == "docker-config-auth" && !user_and_password(&text[secret.0..secret.1]));
            if !kept {
                spans.push(unwrapped.as_ref().map_or(secret, |copy| copy.span(secret)));
            }
            // Count each secret once: a match whose secret ends at or before
            // the end of one already counted is not counted.
            if !kept && secret.1 > counted_to {
                found += 1;
                counted_to = secret.1;
            }
            // A bare value that `main`'s first character would not take
            // (`-`, `=`, a `\`, a Unicode space): the next search starts inside it, past the
            // program, so a later password of the same command, which
            // `main` read, is read here with `main`'s start, from this
            // match's start, and removed and counted too (the senior review
            // r2, finding C).
            // It is counted after the search, unless one of the rule's own
            // matches took it too (a stray quote can carry the variant's
            // search to a later command the rule reads by itself).
            // As on `main`, no such search starts before the last secret it
            // found. A search's result is kept: one that found nothing
            // from a byte finds nothing from any later byte, and one that
            // found a match starting at a byte finds it again from any byte
            // up to there, so a long line of such commands costs about one
            // search, not one per command.
            if let Some(variant) = variant {
                if !kept {
                    own.push(secret);
                }
                if !kept && group == "u" && text[secret.0..].starts_with(|c: char| matches!(c, '-' | '=' | '\\') || c.is_whitespace()) && whole.0 >= past {
                    let next = match last {
                        Some((from, None)) if from <= whole.0 => None,
                        Some((from, Some(next))) if from <= whole.0 && whole.0 <= next.whole.0 => Some(next),
                        _ => {
                            let next = Found::at(variant, text, whole.0);
                            last = Some((whole.0, next));
                            next
                        }
                    };
                    if let Some(next) = next.filter(|next| next.whole.0 == whole.0 && next.secret.0 >= secret.1) {
                        spans.push(next.secret);
                        later.push(next.secret);
                        past = next.secret.0;
                    }
                }
            }
            // Search again from one byte into this match, not from its end,
            // so a match of the same rule that starts inside it is found too
            // (F-51.3b): a token run into the next one, or a secret-word
            // name inside a quoted value. Never from further back than
            // `RESCAN_BYTES` before the furthest match end, so nested
            // matches cost a short search each, not one over the whole text.
            // Not from before this match's secret either: in every rule with
            // a named group, a match starting there finds the same secret
            // or none, and searching from each byte of a long name or scheme
            // costs a search to the end of it per byte. A new rule with a
            // named group must keep that property; add its shapes to the
            // test `f51_3b_starting_at_the_secret_finds_what_starting_before_it_finds`,
            // or, that test being locked, to a new one as F-B11a's
            // `f_b11a_starting_at_the_secret_finds_what_starting_before_it_finds`.
            // A start inside a character is safe: a match never starts there.
            // `yaml-secret-block` starts again from its first block line's
            // start (`Found::resume`), a few bytes before its secret, as
            // that line can hold a header of its own (attack round,
            // 2026-12-25).
            // A flag's value that is not its password (m1, finding D) is
            // searched again from one byte into the match, not from the
            // value, so another branch can read the flag's own name (`-password
            // : '…'`, read by the name form as on `main`).
            reach = reach.max(whole.1);
            at = (whole.0 + 1).max(if not_a_flag_s { 0 } else { resume }).max(reach.saturating_sub(RESCAN_BYTES));
            // A rule on `RESUME_AT_MATCH_END` has no match that starts
            // inside this one and ends anywhere else, so its search starts
            // again at this match's end (F-B11d's attack round).
            if RESUME_AT_MATCH_END.contains(id) {
                at = at.max(whole.1);
            }
            // Only a rule that matches the empty text at the end can move
            // `at` past the end, and then only to one byte past it. The
            // `regex` 1.13.1 docs say `captures_at` panics when the start is
            // past the end, while `regex-automata` 0.4.18 (`Input::set_span`)
            // accepts a start one byte past it and reports no match; recheck
            // this on a version bump. No rule on the list matches the empty
            // text (`f51_3b_no_rule_matches_the_empty_text` checks that
            // precondition), so this guard is a safety line; the same test's
            // `x*` rule pins where it stops.
            if at > text.len() {
                break;
            }
        }
        later.sort_unstable();
        later.dedup();
        found += later.iter().filter(|(start, end)| !own.iter().any(|(from, to)| from < end && start < to)).count();
        if found > 0 {
            counts.push((*id, found));
        }
    }
    spans.sort_unstable();
    let mut out = String::with_capacity(text.len());
    let mut kept_to = 0;
    let mut open: Option<(usize, usize)> = None;
    for (start, end) in spans {
        match open {
            Some((from, to)) if start <= to => open = Some((from, to.max(end))),
            _ => {
                if let Some((from, to)) = open {
                    out.push_str(&text[kept_to..from]);
                    out.push_str(REDACTED);
                    kept_to = to;
                }
                open = Some((start, end));
            }
        }
    }
    if let Some((from, to)) = open {
        out.push_str(&text[kept_to..from]);
        out.push_str(REDACTED);
        kept_to = to;
    }
    out.push_str(&text[kept_to..]);
    Redacted::Text { text: out, counts }
}

/// One match of a rule: the whole match's and its secret's byte ranges,
/// where the next search may start at the earliest (the secret's start but
/// in `YamlSearch`), and the name of the group that holds the secret (empty
/// when none does and the secret is the whole match).
#[derive(Clone, Copy)]
struct Found<'r> {
    whole: (usize, usize),
    secret: (usize, usize),
    resume: usize,
    group: &'r str,
}

impl<'r> Found<'r> {
    /// The leftmost match of `regex` at or after `at`, its secret the first
    /// named group that took part.
    fn at(regex: &'r Regex, text: &str, at: usize) -> Option<Found<'r>> {
        let caps = regex.captures_at(text, at)?;
        let whole = caps.get(0).expect("group 0 is the match");
        let (group, secret) = regex
            .capture_names()
            .flatten()
            .find_map(|name| caps.name(name).map(|found| (name, found)))
            .unwrap_or(("", whole));
        Some(Found { whole: (whole.start(), whole.end()), secret: (secret.start(), secret.end()), resume: secret.start(), group })
    }
}

/// F-B11e1's attack round (m1): whether `secret-assignment`'s bare value
/// after a password flag (`before`, from the match's start to the value:
/// `--password `, ` -passwd `, ` -adminPassword `) is not its password: a
/// value that starts with `(` (a PowerShell subexpression, `-Password
/// (ConvertTo-SecureString …)`), or, after a single-dash flag, with `/`
/// (dscl's `-passwd user_path [old_password | new_password]`, a record's
/// path). After a flag `main` read (`--password`, `--passwd`, or words of
/// ASCII letters and digits joined by `-` before either, in any letter
/// case: `--db-password`), a value that starts with `(` goes, as on
/// `main` (F-B11e1's senior review, major 2). The other forms that share
/// the value (`NAME_PASS=`, `MYSQL_PWD=`, `docker login -p`) do not end in
/// a password word, and keep theirs. Cost: a password that starts with `/`
/// after a single-dash flag stays. After a flag `main` did not read, a
/// value that is only a separator (`:`, `:=`, `?=`, `+=`), or one glued to
/// the `\` of an escaped quote (`:=\"…\"`), is not the flag's either: the
/// search goes on from inside the match, and `main`'s name form reads the
/// separator and the value after it (the senior review r2, finding D).
/// `main` read its words under `(?i)`, so `ſ` (U+017F) reads as `s` and
/// the Kelvin sign (U+212A) as `k`, the only characters outside ASCII
/// that `(?i)[a-z0-9]` takes in `regex` 1.13.1; the flag is read that way
/// here too (finding B, and the fourth fix round's sweep).
fn not_a_flag_s_password(before: &str, value: &str) -> bool {
    let flag = before.trim_matches([' ', '\t']);
    let name: String = flag
        .chars()
        .map(|c| match c {
            '\u{17f}' => 's',
            '\u{212a}' => 'k',
            c => c.to_ascii_lowercase(),
        })
        .collect();
    if !(name.ends_with("password") || name.ends_with("passwd")) {
        return false;
    }
    let mains = name.trim_start_matches(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).strip_prefix("--").is_some_and(|words| {
        let mut words = words.rsplit('-');
        words.next().is_some_and(|last| last == "password" || last == "passwd")
            && words.all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_alphanumeric()))
    });
    (value.starts_with('(') && !mains)
        || (value.starts_with('/') && flag.starts_with('-') && !flag.starts_with("--"))
        || (!mains && matches!(value.strip_suffix('\\').unwrap_or(value), ":" | ":=" | "?=" | "+="))
}

/// Whether `value` is made only of Laravel validation rules joined by `|`
/// (R1), each a name on `LARAVEL_RULES` with or without `:` and parameters.
fn validation_rules(value: &str) -> bool {
    value.split('|').all(|rule| LARAVEL_RULES.contains(&rule.split_once(':').map_or(rule, |(name, _)| name)))
}

/// Whether `value` is one Eloquent cast type on `LARAVEL_CASTS`, with or
/// without `:` and parameters (B2).
fn cast(value: &str) -> bool {
    LARAVEL_CASTS.contains(&value.split_once(':').map_or(value, |(name, _)| name))
}

/// Whether the name before a `=>` value, read from the match up to the
/// value (`'passwords' => '`, `:passwords => "`), is `passwords` in any
/// letter case (B2).
fn brokers(head: &str) -> bool {
    let name = head.rsplit_once("=>").map_or("", |(name, _)| name).trim_end_matches([' ', '\t', '"', '\'', '\\']);
    let start = name.len() - name.bytes().rev().take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-')).count();
    name[start..].eq_ignore_ascii_case("passwords")
}

/// Whether `value` is padded base64 (RFC 4648 section 4) of text that holds
/// a `:` and no control character but a line break or a tab: the
/// `user:password` Docker's `auth` holds (F-B11c), a password that is a
/// whole key file (a `_json_key` login) included.
fn user_and_password(value: &str) -> bool {
    if !value.len().is_multiple_of(4) {
        return false;
    }
    let mut decoded = Vec::with_capacity(value.len() / 4 * 3);
    let (mut bits, mut held) = (0u32, 0u32);
    for byte in value.trim_end_matches('=').bytes() {
        let six = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return false,
        };
        bits = (bits << 6) | u32::from(six);
        held += 6;
        if held >= 8 {
            held -= 8;
            decoded.push((bits >> held) as u8);
            bits &= (1 << held) - 1;
        }
    }
    std::str::from_utf8(&decoded).is_ok_and(|text| text.contains(':') && !text.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')))
}

/// `base64-private-key`'s copy of a text (senior review B1, 2026-12-27).
/// A line break, with a `\r` before it and the spaces and tabs after it,
/// is left out when the character before it is a base64 character and the
/// next line holds only 16 or more base64 characters and then up to two
/// `=`, so base64 wrapped at any width of 16 or more reads as one line
/// wherever a break falls. Only ASCII is left out, so the copy is UTF-8
/// and a character boundary in it is one in the text.
struct Unwrapped {
    text: String,
    /// Where each break left out was in `text`, and the bytes left out up
    /// to it and with it.
    cuts: Vec<(usize, usize)>,
}

impl Unwrapped {
    /// The copy, or `None` when no break is left out.
    fn of(text: &str) -> Option<Unwrapped> {
        let base64 = |byte: &u8| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/');
        let bytes = text.as_bytes();
        let mut breaks = Vec::new();
        for (line_feed, _) in text.match_indices('\n') {
            let start = if line_feed > 0 && bytes[line_feed - 1] == b'\r' { line_feed - 1 } else { line_feed };
            if start == 0 || !base64(&bytes[start - 1]) {
                continue;
            }
            let line = &bytes[line_feed + 1..];
            let indent = line.iter().take_while(|byte| matches!(byte, b' ' | b'\t')).count();
            let run = line[indent..].iter().take_while(|byte| base64(byte)).count();
            let padding = line[indent + run..].iter().take(2).take_while(|byte| **byte == b'=').count();
            if run >= 16 && matches!(&line[indent + run + padding..], [] | [b'\n' | b'\r', ..]) {
                breaks.push((start, line_feed + 1 + indent));
            }
        }
        if breaks.is_empty() {
            return None;
        }
        let (mut copy, mut cuts) = (String::with_capacity(text.len()), Vec::with_capacity(breaks.len()));
        let (mut from, mut left_out) = (0, 0);
        for (start, end) in breaks {
            copy.push_str(&text[from..start]);
            left_out += end - start;
            cuts.push((copy.len(), left_out));
            from = end;
        }
        copy.push_str(&text[from..]);
        Some(Unwrapped { text: copy, cuts })
    }

    /// A byte range of the copy as one of the text: a start at a break
    /// left out goes after it, an end there before it.
    fn span(&self, (start, end): (usize, usize)) -> (usize, usize) {
        let left_out = |at: usize, with_it: bool| {
            let cuts = self.cuts.partition_point(|&(cut, _)| cut < at || (with_it && cut == at));
            cuts.checked_sub(1).map_or(0, |last| self.cuts[last].1)
        };
        (start + left_out(start, true), end + left_out(end, false))
    }
}

/// `yaml-secret-block`'s search (S1, attack round 2026-12-25). Searched
/// from every line, the rule's 48 column branches cost seconds on a
/// megabyte of secret-named headers, and reading a match's groups over its
/// whole block cost as much again. Here a header search finds each line a
/// match could start at, and the rule's regex, anchored there, finds the
/// match, one form at a time in the rule's order. The secret is the match
/// from the first block line's first character after its prefix and
/// indent, read off the lines without the regex. It finds what the rule's
/// regex finds (`f_b11b_attack_round_yaml_search_finds_what_the_rule_s_regex_finds`).
struct YamlSearch {
    header: Regex,
    forms: [(Lead, Regex); 3],
}

/// A YAML block line's prefix, for reading where its text starts.
#[derive(Clone, Copy)]
enum Lead {
    /// A diff's one character.
    Diff,
    /// None.
    Plain,
    /// `cat -n`'s spaces, number and tab, or `grep -n`'s run with no space.
    Number,
}

impl Lead {
    /// Where the text of `line` starts after this prefix and the indent, or
    /// `None` for a blank line (prefix, spaces and tabs only).
    fn text_start(self, line: &str) -> Option<usize> {
        let bytes = line.as_bytes();
        let mut at = 0;
        match self {
            Lead::Diff => at += usize::from(matches!(bytes.first(), Some(b'-' | b'+' | b' '))),
            Lead::Plain => {}
            Lead::Number => {
                while bytes.get(at) == Some(&b' ') {
                    at += 1;
                }
                while bytes.get(at).is_some_and(|byte| !matches!(byte, b' ' | b'\t' | b'\r' | b'\n')) {
                    at += 1;
                }
            }
        }
        while bytes.get(at).is_some_and(|byte| matches!(byte, b' ' | b'\t')) {
            at += 1;
        }
        (at < bytes.len() && !matches!(bytes[at], b'\r' | b'\n')).then_some(at)
    }
}

impl YamlSearch {
    /// The search, compiled once; `None` when a pattern does not compile,
    /// and then `redact` uses the rule's regex as for any other rule.
    fn get() -> Option<&'static YamlSearch> {
        static SEARCH: OnceLock<Option<YamlSearch>> = OnceLock::new();
        SEARCH
            .get_or_init(|| {
                let anchored = |blocks: &str| Regex::new(&format!(r"\A(?i:{blocks})")).ok();
                Some(YamlSearch {
                    header: Regex::new(concat!(r#"(?im)^(?:"#, yaml_diff_lead!(), r"|", yaml_number_lead!(), r#")?[ ]*(?:- )?"#, yaml_header!())).ok()?,
                    forms: [
                        (Lead::Diff, anchored(yaml_diff_blocks!())?),
                        (Lead::Plain, anchored(yaml_plain_blocks!())?),
                        (Lead::Number, anchored(yaml_number_blocks!())?),
                    ],
                })
            })
            .as_ref()
    }

    /// The leftmost match of `yaml-secret-block` at or after `at`. The next
    /// search may start at the first block line's start (`resume`), as that
    /// line can be a header of its own whose block runs on past this one.
    fn find_at(&self, text: &str, at: usize) -> Option<Found<'static>> {
        let mut from = at;
        while let Some(line) = self.header.find_at(text, from) {
            let start = line.start();
            let rest = &text[start..];
            for (lead, form) in &self.forms {
                let Some(found) = form.find(rest) else { continue };
                // The header's line break, then blank lines, then the first
                // block line: every match has them.
                let mut line_start = rest.find('\n')? + 1;
                loop {
                    let line_end = rest[line_start..].find('\n').map_or(rest.len(), |end| line_start + end);
                    if let Some(text_start) = lead.text_start(&rest[line_start..line_end]) {
                        return Some(Found {
                            whole: (start, start + found.end()),
                            secret: (start + line_start + text_start, start + found.end()),
                            resume: start + line_start,
                            group: "",
                        });
                    }
                    line_start = line_end + 1;
                }
            }
            from = start + 1;
        }
        None
    }
}

/// Replace each `<private>` ... `</private>` block, tags included, by one
/// space, and count the blocks. An unclosed `<private>` removes the rest of
/// the text.
fn strip_private(text: &str) -> (String, usize) {
    const OPEN: &str = "<private>";
    const CLOSE: &str = "</private>";
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    let mut blocks = 0;
    while let Some(start) = rest.find(OPEN) {
        blocks += 1;
        kept.push_str(&rest[..start]);
        kept.push(' ');
        let after = &rest[start + OPEN.len()..];
        match after.find(CLOSE) {
            Some(end) => rest = &after[end + CLOSE.len()..],
            None => return (kept, blocks),
        }
    }
    kept.push_str(rest);
    (kept, blocks)
}

/// The tags of a `<private>` block, as `strip_private` reads them.
const PRIVATE_OPEN: &str = "<private>";
const PRIVATE_CLOSE: &str = "</private>";
/// A private key's first and last lines, as the `pem-private-key` rule reads
/// them.
const KEY_BEGIN: &str = r"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----";
const KEY_END: &str = r"-----END (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----";

/// What one text's `<private>` tags and private-key lines say about a block
/// that may go on in another text (F-B8). `private_open` and `key_open` are
/// read as `redact` reads the text: `<private>` blocks first, then keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BlockMarks {
    /// The text ends inside a `<private>` block: its last `<private>` has no
    /// `</private>` after it.
    pub(crate) private_open: bool,
    /// The text ends inside a private key: the `pem-private-key` rule,
    /// reading the text with its `<private>` blocks removed, removes its end.
    pub(crate) key_open: bool,
    /// No letter or digit (`char::is_alphanumeric`, any script) comes after
    /// the last `<private>` or BEGIN line, in the text or in the text with
    /// its `<private>` blocks removed: whitespace, ` -->`, a zero-width
    /// space, a byte order mark or a NUL is not text of the block. A
    /// backslash and `n` written out is (a letter).
    pub(crate) bare: bool,
    /// The text holds a BEGIN line, or does once its `<private>` blocks are
    /// removed.
    pub(crate) begin: bool,
    /// The text holds a `</private>` or an END line, or an END line once its
    /// `<private>` blocks are removed, whether or not a block of the same
    /// text ends there.
    pub(crate) closing: bool,
}

impl BlockMarks {
    /// What, put after the text, ends the blocks it ends inside, so that
    /// `redact` of the text with it returns what `redact` of the text alone
    /// returns: a `</private>`, then a line break and an END line.
    pub(crate) fn closer(self) -> &'static str {
        match (self.private_open, self.key_open) {
            (false, false) => "",
            (true, false) => "</private>",
            (false, true) => "\n-----END PRIVATE KEY-----",
            (true, true) => "</private>\n-----END PRIVATE KEY-----",
        }
    }
}

/// Read one text's `BlockMarks` (F-B8).
pub(crate) fn block_marks(text: &str) -> BlockMarks {
    static READERS: OnceLock<Option<Readers>> = OnceLock::new();
    let readers = READERS.get_or_init(|| {
        Some(Readers { begin: Regex::new(KEY_BEGIN).ok()?, end: Regex::new(KEY_END).ok()?, key: compile(&RULES[..1])? })
    });
    block_marks_with(text, readers.as_ref())
}

/// What `block_marks` reads with: a key's first and last lines, and the
/// `pem-private-key` rule alone.
struct Readers {
    begin: Regex,
    end: Regex,
    key: Vec<(&'static str, Regex)>,
}

/// `block_marks` with the readers passed in, so a test can pass none. With
/// none every field is true, so the caller keeps only the marker.
///
/// The key's lines are read both in the text and in the text with its
/// `<private>` blocks removed, which is what the rules read: a removed block
/// leaves one space, which can join a line. A BEGIN line is found even when
/// it shares its dashes with the line before, as the rule finds it when it
/// searches again from inside a match (F-51.3b).
fn block_marks_with(text: &str, readers: Option<&Readers>) -> BlockMarks {
    let Some(Readers { begin, end, key }) = readers else {
        return BlockMarks { private_open: true, key_open: true, bare: true, begin: true, closing: true };
    };
    let (kept, _) = strip_private(text);
    let last_begin = |text: &str| {
        let (mut last, mut at) = (None, 0);
        while let Some(line) = begin.find_at(text, at) {
            (last, at) = (Some(line.end()), line.start() + 1);
        }
        last
    };
    let bare = |text: &str, mark: Option<usize>| mark.is_some_and(|at| !text[at..].chars().any(char::is_alphanumeric));
    let last_tag = text.rfind(PRIVATE_OPEN).map(|at| at + PRIVATE_OPEN.len());
    let (text_begin, kept_begin) = (last_begin(text), last_begin(&kept));
    // The rule removes a line break and a dot put after the text only when
    // a key it reads runs to the end.
    let key_open = match redact_with(&format!("{kept}\n."), Some(key)) {
        Redacted::Text { text, .. } => !text.ends_with("\n."),
        Redacted::Withheld(_) => true,
    };
    BlockMarks {
        private_open: last_tag.is_some_and(|at| !text[at..].contains(PRIVATE_CLOSE)),
        key_open,
        bare: bare(text, last_tag.max(text_begin)) || bare(&kept, kept_begin),
        begin: text_begin.is_some() || kept_begin.is_some(),
        closing: text.contains(PRIVATE_CLOSE) || end.is_match(text) || end.is_match(&kept),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        compile, redact, redact_with, Redacted, Rule, Withheld, REDACTED, REDACT_SCAN_MAX_BYTES,
        RULES,
    };

    /// Not a test. A seeded generator (SplitMix64), so every run makes the
    /// same inputs and a failure names the seed that made it. No token here
    /// was issued by any vendor: each is built in the test from a prefix and
    /// generated characters, and no whole token is written in this file.
    struct Gen(std::cell::Cell<u64>);

    impl Gen {
        fn new(seed: u64) -> Self {
            Self(std::cell::Cell::new(seed))
        }
        fn next(&self) -> u64 {
            self.0.set(self.0.get().wrapping_add(0x9e37_79b9_7f4a_7c15));
            let mut z = self.0.get();
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }
        fn below(&self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
        fn text(&self, alphabet: &str, len: usize) -> String {
            let chars: Vec<char> = alphabet.chars().collect();
            (0..len).map(|_| chars[self.below(chars.len())]).collect()
        }
        /// `min` to `min + 40` characters from `alphabet`; exactly `min`
        /// one time in four, so the shortest form is always tried.
        fn body(&self, alphabet: &str, min: usize) -> String {
            let len = if self.below(4) == 0 { min } else { min + self.below(41) };
            self.text(alphabet, len)
        }
    }

    /// The rule ids, written out apart from `RULES`, so a rule removed from
    /// the list fails the property test instead of dropping out of it.
    const EXPECTED: [&str; 55] = [
        "pem-private-key", "github-token", "gitlab-token", "npm-token", "pypi-token",
        "huggingface-token", "docker-token", "vault-token", "sentry-token", "grafana-token",
        "tailscale-key", "doppler-token", "linear-key", "buildkite-token", "aws-access-key-id",
        "google-api-key", "slack-token", "slack-webhook", "discord-webhook", "stripe-key",
        "sendgrid-key", "anthropic-key", "openai-key", "supabase-secret-key", "digitalocean-token",
        "shopify-token", "replicate-token", "notion-token", "groq-key", "xai-key",
        "telegram-bot-token", "age-secret-key", "jwt", "authorization-header", "bearer-token",
        "url-password", "secret-assignment", "key-assignment", "curl-user-password", "mysql-password",
        "netrc-password", "python-auth-password", "yaml-secret-block", "base64-private-key", "azure-sas-signature",
        "docker-config-auth", "session-cookie", "jwk-private-key", "aws-secret-access-key", "odbc-password",
        "name-value-secret", "atlassian-api-token", "sql-password", "shell-secret-setting", "wrapped-mysql-password",
    ];

    const ALNUM: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    const LOWER_HEX: &str = "0123456789abcdef";
    const URLSAFE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";
    const BASE64: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const BECH32: &str = "QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L";

    /// Not a test. One fake secret in the format of `rule`, as the vendor or
    /// standard describes it: the text to plant, and the part of it that
    /// must not survive. Written apart from `RULES`, so a rule that drifts
    /// from its format fails here. A rule with no fake panics, so a rule
    /// cannot be added without one.
    fn fake(rule: &str, g: &Gen) -> (String, String) {
        let pick = |g: &Gen, items: &[&str]| items[g.below(items.len())].to_string();
        let token = |g: &Gen, prefix: String, alphabet: &str, min: usize| {
            let t = format!("{prefix}{}", g.body(alphabet, min));
            (t.clone(), t)
        };
        match rule {
            "pem-private-key" => {
                let label = pick(g, &["PRIVATE KEY", "ENCRYPTED PRIVATE KEY", "RSA PRIVATE KEY", "EC PRIVATE KEY", "OPENSSH PRIVATE KEY", "PGP PRIVATE KEY BLOCK"]);
                let lines: Vec<String> = (0..2 + g.below(60)).map(|_| g.text(BASE64, 64)).collect();
                let body = lines.join("\n");
                let end = if g.below(4) == 0 { String::new() } else { format!("\n-----END {label}-----") };
                (format!("-----BEGIN {label}-----\n{body}{end}"), body)
            }
            "github-token" => match g.below(3) {
                0 => token(g, pick(g, &["ghp_", "gho_", "ghu_", "ghr_"]), ALNUM, 36),
                1 => token(g, format!("github_pat_{}_", g.text(ALNUM, 22)), ALNUM, 59),
                _ => token(g, "ghs_".into(), "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-", 36),
            },
            "gitlab-token" => token(g, format!("{}-", pick(g, &["glpat", "gloas", "gldt", "glrt", "glrtr", "glcbt", "glptt", "glft", "glimt", "glagent", "glwt", "glsoat", "glffct"])), URLSAFE, 20),
            "npm-token" => token(g, "npm_".into(), ALNUM, 36),
            "pypi-token" => token(g, "pypi-".into(), URLSAFE, 85),
            "huggingface-token" => token(g, "hf_".into(), ALNUM, 34),
            "docker-token" => token(g, pick(g, &["dckr_pat_", "dckr_oat_"]), URLSAFE, 27),
            "vault-token" => token(g, pick(g, &["hvs.", "hvb.", "hvr."]), URLSAFE, 24),
            "sentry-token" => match g.below(2) {
                0 => token(g, pick(g, &["sntryu_", "sntrya_", "sntryi_"]), LOWER_HEX, 64),
                _ => {
                    let prefix = format!("{}{}_", pick(g, &["sntrys_", "sntryc_"]), g.body(BASE64, 120));
                    token(g, prefix, BASE64, 43)
                }
            },
            "grafana-token" => match g.below(2) {
                0 => token(g, format!("glsa_{}_", g.text(ALNUM, 32)), LOWER_HEX, 8),
                _ => token(g, "glc_".into(), BASE64, 40),
            },
            "tailscale-key" => token(g, format!("tskey-{}-", pick(g, &["api", "auth", "client", "scim", "webhook"])), "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-", 30),
            "doppler-token" => match g.below(2) {
                0 => token(g, format!("dp.{}.", pick(g, &["ct", "pt", "sa", "said", "scim", "audit"])), ALNUM, 40),
                _ => token(g, format!("dp.st.{}", pick(g, &["", "dev.", "prd_web-1."])), ALNUM, 40),
            },
            "linear-key" => token(g, pick(g, &["lin_api_", "lin_oauth_"]), ALNUM, 40),
            "buildkite-token" => token(g, pick(g, &["bkua_", "bkaa_", "bkaj_", "bkct_", "bktx_"]), ALNUM, 40),
            "aws-access-key-id" => token(g, pick(g, &["AKIA", "ASIA"]), UPPER, 16),
            "google-api-key" => token(g, "AIza".into(), URLSAFE, 35),
            "slack-token" => {
                let prefix = format!("{}-{}-{}-", pick(g, &["xoxb", "xoxp", "xoxe", "xapp", "xwfp"]), g.text("0123456789", 11), g.text("0123456789", 11));
                token(g, prefix, LOWER_HEX, 32)
            }
            "slack-webhook" => {
                let path = format!("T{}/B{}/{}", g.text(UPPER, 8), g.text(UPPER, 8), g.text(ALNUM, 24));
                (format!("https://hooks.slack.com/services/{path}"), path)
            }
            "discord-webhook" => {
                let secret = g.body(URLSAFE, 60);
                let base = pick(g, &["discord.com/api", "discord.com/api/v10", "discordapp.com/api"]);
                (format!("https://{base}/webhooks/{}/{secret}", g.text("0123456789", 18)), secret)
            }
            "stripe-key" => match g.below(3) {
                0 => token(g, pick(g, &["sk_live_", "sk_test_", "rk_live_", "rk_test_"]), ALNUM, 24),
                1 => token(g, "sk_org_".into(), "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_", 24),
                _ => token(g, "whsec_".into(), BASE64, 32),
            },
            "sendgrid-key" => token(g, format!("SG.{}.", g.text(URLSAFE, 22)), URLSAFE, 43),
            "anthropic-key" => token(g, pick(g, &["sk-ant-api03-", "sk-ant-admin01-"]), URLSAFE, 80),
            "supabase-secret-key" => token(g, "sb_secret_".into(), URLSAFE, 30),
            "digitalocean-token" => token(g, pick(g, &["dop_v1_", "doo_v1_", "dor_v1_"]), LOWER_HEX, 64),
            "shopify-token" => token(g, pick(g, &["shpat_", "shppa_"]), LOWER_HEX, 32),
            "replicate-token" => token(g, "r8_".into(), ALNUM, 37),
            "notion-token" => token(g, "ntn_".into(), ALNUM, 40),
            "groq-key" => token(g, "gsk_".into(), ALNUM, 52),
            "xai-key" => token(g, "xai-".into(), ALNUM, 80),
            "telegram-bot-token" => {
                let t = format!("{}:{}", g.text("0123456789", 9), g.text(URLSAFE, 35));
                match g.below(2) {
                    0 => (t.clone(), t),
                    _ => (format!("https://api.telegram.org/bot{t}/getMe"), t),
                }
            }
            "age-secret-key" => {
                let t = format!("AGE-SECRET-KEY-{}1{}", pick(g, &["", "PQ-"]), g.body(BECH32, 58));
                if g.below(2) == 0 { (t.clone(), t) } else { (t.to_lowercase(), t.to_lowercase()) }
            }
            "jwt" => {
                let t = format!("eyJ{}.eyJ{}.{}", g.body(URLSAFE, 20), g.body(URLSAFE, 40), g.body(URLSAFE, 43));
                (t.clone(), t)
            }
            "authorization-header" => {
                let secret = g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~+/", 20);
                let name = pick(g, &["Authorization", "authorization", "AUTHORIZATION", "Proxy-Authorization"]);
                let scheme = pick(g, &["Bearer", "bearer", "Basic", "token", "Bot"]);
                let line = match g.below(3) {
                    0 => format!("{name}: {scheme} {secret}"),
                    1 => format!("\"{name}\": \"{scheme} {secret}\""),
                    _ => format!("'{name}': '{scheme} {secret}'"),
                };
                (line, secret)
            }
            "url-password" => {
                let secret = g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!$&()*+,;=._~-", 10);
                let scheme = pick(g, &["postgres", "https", "mysql", "redis", "amqp", "git+ssh"]);
                (format!("{scheme}://user_{}:{secret}@db.example.test:5432/app", g.text(LOWER_HEX, 4)), secret)
            }
            "secret-assignment" => {
                let name = pick(g, &["PASSWORD", "DB_PASSWORD", "api_key", "API-KEY", "client_secret", "AUTH_TOKEN", "passwd", "Passphrase", "aws_secret_access_key", "PRIVATE_KEY", "credentials", "x-api-key"]);
                let secret = g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&*+-./?@^_|~", 10);
                let line = match g.below(5) {
                    0 => format!("{name}={secret}"),
                    1 => format!("{name}: \"{secret}\""),
                    2 => format!("\"{name}\": \"{secret}\""),
                    3 => format!("{name} {} {secret}", pick(g, &[":=", "?=", "+="])),
                    _ => format!("{name} = '{secret}'"),
                };
                (line, secret)
            }
            "openai-key" => match g.below(4) {
                // F-B11d: a legacy user key, `sk-`, 20 letters and digits,
                // `T3BlbkFJ` (the base64 of `OpenAI`), and 20 more.
                0 => {
                    let t = format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 20));
                    (t.clone(), t)
                }
                _ => token(g, pick(g, &["sk-proj-", "sk-svcacct-", "sk-admin-"]), URLSAFE, 20),
            },
            "bearer-token" => {
                // A quote before the word: `contexts` glues an `x` in front,
                // and `xBearer` has no word boundary.
                let secret = format!("{}{}", g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~+/", 20), "=".repeat(g.below(3)));
                (format!("'{} {secret}'", pick(g, &["Bearer", "bearer", "BEARER"])), secret)
            }
            "key-assignment" => {
                let name = pick(g, &["SIGNING_KEY", "webhook_key", "stripe-key", "ENCRYPTION_KEY", "license-key"]);
                // 15 to 55 characters of the value alphabet, a digit put in
                // at any place, and one more letter when it would end in `.`.
                let mut secret = g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-+/=.", 15);
                secret.insert(g.below(secret.len() + 1), char::from(b'0' + g.below(10) as u8));
                if secret.ends_with('.') {
                    secret.push('q');
                }
                let line = match g.below(5) {
                    0 => format!("{name}={secret}"),
                    1 => format!("{name}: \"{secret}\""),
                    2 => format!("\"{name}\": \"{secret}\""),
                    3 => format!("{name} {} {secret}", pick(g, &[":=", "?=", "+="])),
                    _ => format!("{name} = '{secret}'"),
                };
                (line, secret)
            }
            "curl-user-password" | "mysql-password" | "netrc-password" => {
                // After `$ `, so the glued letter of `contexts` stays outside
                // the program's name and the netrc keywords.
                let secret = format!("{}{}", g.text(ALNUM, 1), g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&*+-./:;=?@^_|~,", 10));
                let quoted = match g.below(3) {
                    0 => secret.clone(),
                    1 => format!("'{secret}'"),
                    _ => format!("\"{secret}\""),
                };
                let line = match rule {
                    "curl-user-password" => {
                        let opt = pick(g, &["-u ", "-u", "--user ", "--user=", "-U ", "--proxy-user "]);
                        let cred = format!("u{}:{secret}", g.text(LOWER_HEX, 5));
                        let cred = match g.below(3) {
                            0 => cred,
                            1 => format!("'{cred}'"),
                            _ => format!("\"{cred}\""),
                        };
                        match g.below(3) {
                            0 => format!("$ curl -s {opt}{cred} https://api.example.test/v1"),
                            1 => format!("$ curl https://api.example.test/v1 -X POST {opt}{cred}"),
                            _ => format!("$ curl -s \\\n  {opt}{cred} \\\n  https://api.example.test/v1"),
                        }
                    }
                    "mysql-password" => {
                        let prog = pick(g, &["mysql", "mysqldump", "mysqladmin", "mariadb", "mariadb-dump"]);
                        match g.below(3) {
                            0 => format!("$ {prog} -u root -p{quoted} app_db"),
                            1 => format!("$ sudo {prog} -h 127.0.0.1 -P 3306 -p{quoted} -e 'select 1'"),
                            _ => format!("$ {prog} -u root \\\n  -p{quoted} app_db"),
                        }
                    }
                    _ => {
                        // A netrc value is bare or in double quotes.
                        let pw = if quoted.starts_with('\'') { secret.clone() } else { quoted };
                        let host = format!("h{}.example.test", g.text(LOWER_HEX, 4));
                        let entry = match g.below(4) {
                            0 => format!("machine {host} login someone password {pw}"),
                            1 => format!("machine {host}\nlogin someone\npassword {pw}"),
                            2 => format!("machine {host}\n\tlogin someone\n\taccount acct\n\tpassword {pw}\n"),
                            _ => format!("default login anonymous password {pw}"),
                        };
                        format!("$ cat .netrc\n{entry}")
                    }
                };
                (line, secret)
            }
            "python-auth-password" => {
                // A user and password pair for Python requests' `auth`, or
                // its Basic and Digest classes, after other words, so the
                // glued letter of `contexts` stays outside `auth`.
                let call = pick(g, &["auth=(", "auth = (", "auth=HTTPBasicAuth(", "auth=HTTPDigestAuth("]);
                let user = pick(g, &["\"user\"", "'admin'", "USERNAME"]);
                let secret = format!("{}{}", g.text(ALNUM, 1), g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&*+-./:;=?@^_|~,", 10));
                let pw = if g.below(2) == 0 { format!("\"{secret}\"") } else { format!("'{secret}'") };
                (format!("r = requests.get(url, {call}{user}, {pw}))"), secret)
            }
            "yaml-secret-block" => {
                // A block scalar under a secret name (YAML 1.2.2 section
                // 8.1), its header on the second line, so the indent
                // `contexts` gives a first line leaves the name's column.
                let name = pick(g, &["password", "db_password", "client_secret", "api_key", "authToken"]);
                let header = pick(g, &["|", "|-", "|+", ">", ">-"]);
                let secret = format!("{}{}", g.text(ALNUM, 1), g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&*+-./:;=?@^_|~,", 10));
                (format!("db:\n  {name}: {header}\n    {secret}\n  user: app"), secret)
            }
            "base64-private-key" => {
                // A private key's PEM text in base64, on one line, as a
                // kubeconfig's `client-key-data` or a TLS Secret's
                // `tls.key` holds it; encoded here, at test time.
                let base64 = |bytes: &[u8]| -> String {
                    bytes
                        .chunks(3)
                        .flat_map(|chunk| {
                            let n = chunk.iter().fold(0u32, |acc, b| (acc << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
                            (0..4).map(move |i| if i <= chunk.len() { BASE64.as_bytes()[((n >> (18 - 6 * i)) & 63) as usize] as char } else { '=' })
                        })
                        .collect()
                };
                let label = pick(g, &["PRIVATE KEY", "RSA PRIVATE KEY", "EC PRIVATE KEY", "DSA PRIVATE KEY", "OPENSSH PRIVATE KEY", "ENCRYPTED PRIVATE KEY"]);
                let pem = format!("-----BEGIN {label}-----\n{}\n-----END {label}-----\n", g.body(BASE64, 40));
                let key = base64(pem.as_bytes());
                (key.clone(), key)
            }
            "azure-sas-signature" => {
                // A service SAS URL (Azure's "Create a service SAS" page):
                // `sig` is the base64 of a 32-byte HMAC-SHA256, 43
                // characters and `=`, with `+`, `/` and `=` URL-escaped or
                // not.
                let escaped = g.below(2) == 0;
                let mut sig: String = g
                    .text(BASE64, 43)
                    .chars()
                    .map(|c| match (c, escaped) {
                        ('+', true) => "%2B".to_string(),
                        ('/', true) => "%2F".to_string(),
                        _ => c.to_string(),
                    })
                    .collect();
                sig.push_str(if escaped { "%3D" } else { "=" });
                let account = g.text("abcdefghijklmnopqrstuvwxyz0123456789", 3 + g.below(20));
                (format!("https://{account}.blob.core.windows.net/files/report.csv?sp=r&st=2026-12-27T01:00:00Z&se=2026-12-28T01:00:00Z&spr=https&sv=2022-11-02&sr=b&sig={sig}"), sig)
            }
            "docker-config-auth" => {
                // A Docker `config.json` with no credential store: `auth` is
                // the base64 of `user:password` (docker/cli's `encodeAuth`),
                // encoded here, at test time; on one line or as Docker
                // writes the file, with tabs.
                let base64 = |bytes: &[u8]| -> String {
                    bytes
                        .chunks(3)
                        .flat_map(|chunk| {
                            let n = chunk.iter().fold(0u32, |acc, b| (acc << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
                            (0..4).map(move |i| if i <= chunk.len() { BASE64.as_bytes()[((n >> (18 - 6 * i)) & 63) as usize] as char } else { '=' })
                        })
                        .collect()
                };
                let user = pick(g, &["ci-bot", "admin", "deploy"]);
                let auth = base64(format!("{user}:{}{}", g.text(ALNUM, 1), g.body(ALNUM, 11)).as_bytes());
                let host = pick(g, &["registry.example.test", "https://index.docker.io/v1/", "ghcr.io"]);
                let text = if g.below(2) == 0 {
                    format!("{{\"auths\":{{\"{host}\":{{\"auth\":\"{auth}\"}}}}}}")
                } else {
                    format!("{{\n\t\"auths\": {{\n\t\t\"{host}\": {{\n\t\t\t\"auth\": \"{auth}\"\n\t\t}}\n\t}}\n}}")
                };
                (text, auth)
            }
            "session-cookie" => {
                // A web framework's session cookie under its default name,
                // in a request's `Cookie` or a response's `Set-Cookie`
                // header; the value holds a digit.
                let name = pick(g, &["sessionid", "PHPSESSID", "JSESSIONID", "ASP.NET_SessionId", "connect.sid", "laravel_session", "_shop_session"]);
                let value = format!("{}{}", g.text("0123456789", 1), g.body("abcdefghijklmnopqrstuvwxyz0123456789ABCDEF%.-_", 15));
                let text = if g.below(2) == 0 { format!("Cookie: theme=dark; {name}={value}") } else { format!("Set-Cookie: {name}={value}; Path=/; HttpOnly") };
                (text, value)
            }
            "jwk-private-key" => {
                // A private JSON Web Key (RFC 7517, 7518 and 8037): the `d`
                // of an EC or OKP key, in the RFC examples' member order or
                // sorted by name, or a symmetric key's `k`.
                let (x, y, d) = (g.text(URLSAFE, 43), g.text(URLSAFE, 43), g.text(URLSAFE, 43));
                let text = match g.below(4) {
                    0 => format!("{{\"kty\":\"EC\",\"crv\":\"P-256\",\"x\":\"{x}\",\"y\":\"{y}\",\"d\":\"{d}\"}}"),
                    1 => format!("{{\"kty\":\"OKP\",\"crv\":\"Ed25519\",\"d\":\"{d}\",\"x\":\"{x}\"}}"),
                    2 => format!("{{\"crv\":\"P-256\",\"d\":\"{d}\",\"kty\":\"EC\",\"x\":\"{x}\",\"y\":\"{y}\"}}"),
                    _ => format!("{{\n  \"kty\": \"oct\",\n  \"k\": \"{d}\"\n}}"),
                };
                (text, d)
            }
            "aws-secret-access-key" => {
                // An access key's row in the AWS console's `.csv` file, under
                // its header line: the id, then the 40-character secret
                // access key.
                let id = format!("{}{}", pick(g, &["AKIA", "ASIA"]), g.text(UPPER, 16));
                let secret = g.text(BASE64, 40);
                let text = if g.below(2) == 0 {
                    format!("Access key ID,Secret access key\n{id},{secret}\n")
                } else {
                    let account = g.text("0123456789", 12);
                    format!("User name,Password,Access key ID,Secret access key,Console login link\nci-bot,,{id},{secret},https://{account}.signin.aws.amazon.com/console\n")
                };
                (text, secret)
            }
            "odbc-password" => {
                // An ODBC connection string (SQLDriverConnect's grammar):
                // its `PWD`, in any letter case, bare or in braces.
                let key = pick(g, &["Pwd", "PWD", "pwd"]);
                let pw = format!("{}{}", g.text(ALNUM, 1), g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#%&*+-./:<>?@^_|~", 9));
                let value = if g.below(2) == 0 { pw.clone() } else { format!("{{{pw}}}") };
                (format!("Driver={{ODBC Driver 18 for SQL Server}};Server=tcp:db.example.test,1433;Database=app;Uid=sa;{key}={value};Encrypt=yes;"), pw)
            }
            "name-value-secret" => {
                // A Kubernetes container's `env` entry, as YAML (bare or
                // quoted value) or as JSON: a secret-named `name`, then its
                // `value`.
                let name = pick(g, &["DB_PASSWORD", "API_KEY", "POSTGRES_PASSWORD", "GITHUB_TOKEN", "client_secret"]);
                let value = format!("{}{}", g.text(ALNUM, 1), g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!%*+-./:=?@^_~", 9));
                let text = match g.below(3) {
                    0 => format!("env:\n- name: {name}\n  value: {value}\n"),
                    1 => format!("env:\n  - name: {name}\n    value: \"{value}\"\n"),
                    _ => format!("\"env\": [{{\"name\": \"{name}\", \"value\": \"{value}\"}}]"),
                };
                (text, value)
            }
            "atlassian-api-token" => {
                // F-B11d: an Atlassian API token as users report it, the
                // header `ATATT3xFfGF0`, base64url characters (171 in every
                // report; Atlassian calls the length varied), `=` and 8
                // capital hex digits.
                let t = format!("ATATT3xFfGF0{}={}", g.body(URLSAFE, 171), g.text("0123456789ABCDEF", 8));
                (t.clone(), t)
            }
            "sql-password" => {
                // F-B11e1: MySQL's current password after `REPLACE`, in
                // `ALTER USER … IDENTIFIED BY` or `SET PASSWORD`, or the text
                // of `PASSWORD('…')` in capitals, after other words, so the
                // glued letter of `contexts` stays outside them.
                let secret = format!("{}{}", g.text(ALNUM, 1), g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&*+-./:;=?@^_|~,", 10));
                let new = g.text(ALNUM, 12);
                let line = match g.below(4) {
                    0 => format!("ALTER USER USER() IDENTIFIED BY '{new}' REPLACE '{secret}' RETAIN CURRENT PASSWORD;"),
                    1 => format!("ALTER USER USER() IDENTIFIED BY RANDOM PASSWORD REPLACE \"{secret}\";"),
                    2 => format!("mysql> SET PASSWORD = '{new}' REPLACE '{secret}';"),
                    _ => format!("mysql> SET PASSWORD FOR 'app'@'%' = PASSWORD('{secret}');"),
                };
                (line, secret)
            }
            "shell-secret-setting" => {
                // F-B11e1: a `_PASS` or `MYSQL_PWD` name set by PowerShell's
                // `$env:`, csh's `setenv` or fish's `set -gx`, or an AWS
                // secret set by `aws configure set`, after a prompt, so the
                // glued letter of `contexts` stays outside them.
                let secret = format!("{}{}", g.text(ALNUM, 1), g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&*+-./:;=?@^_|~,", 10));
                let name = pick(g, &["DB_PASS", "SMTP_PASS", "MYSQL_PWD"]);
                let line = match g.below(4) {
                    0 => format!("PS C:\\> $env:{name} = '{secret}'"),
                    1 => format!("% setenv {name} {secret}"),
                    2 => format!("> set -gx {name} {secret}"),
                    _ => format!("$ aws configure set {} {secret}", pick(g, &["aws_secret_access_key", "profile.dev.aws_secret_access_key", "aws_session_token"])),
                };
                (line, secret)
            }
            "wrapped-mysql-password" => {
                // F-B11e1's attack round: `mysql-password`'s value glued to
                // `-p`, with the program behind `docker`, `docker-compose`,
                // `podman`, `kubectl`, `ssh` or `timeout` and their words,
                // after a prompt, so the glued letter of `contexts` stays
                // outside them.
                let secret = format!("{}{}", g.text(ALNUM, 1), g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&*+-./:;=?@^_|~,", 10));
                let prog = pick(g, &["mysql", "mysqldump", "mysqladmin", "mariadb", "mariadb-dump"]);
                let quoted = match g.below(3) {
                    0 => secret.clone(),
                    1 => format!("'{secret}'"),
                    _ => format!("\"{secret}\""),
                };
                let line = match g.below(5) {
                    0 => format!("$ docker exec db {prog} -h 127.0.0.1 -P 3306 -p{quoted} -e 'select 1'"),
                    1 => format!("$ docker compose exec db {prog} -uroot -p{quoted} app_db"),
                    2 => format!("$ ssh db1 {prog} -uroot -p{quoted} app_db"),
                    3 => format!("$ kubectl exec -it db-0 -- {prog} -uroot -p{quoted}"),
                    _ => format!("$ timeout 10 {prog} -uroot -p{quoted} -e 'select 1'"),
                };
                (line, secret)
            }
            other => panic!("no fake for rule {other}: add one before adding the rule"),
        }
    }

    /// Not a test. The places a secret is planted: alone, after `=`, inside
    /// JSON-decoded text, between hyphens and other punctuation, glued to a
    /// letter in front, and inside prose with a line break.
    fn contexts(planted: &str) -> Vec<String> {
        vec![
            planted.to_string(),
            format!("value={planted}"),
            format!("{{\"data\": \"{planted}\", \"n\": 1}}"),
            format!("-{planted}-"),
            format!("({planted})."),
            format!("'{planted}'"),
            format!("x{planted}"),
            format!("the build printed\n  {planted}\nand then stopped."),
        ]
    }

    /// Not a test. The text `redact` returned, or a panic naming the input.
    fn text_of(input: &str) -> (String, Vec<(&'static str, usize)>) {
        match redact(input) {
            Redacted::Text { text, counts } => (text, counts),
            other => panic!("withheld {other:?} for {input:?}"),
        }
    }

    /// Not a test. Whether any 8 characters in a row of `secret` survive.
    fn leaks(out: &str, secret: &str) -> Option<String> {
        let chars: Vec<char> = secret.chars().collect();
        chars
            .windows(8)
            .map(|w| w.iter().collect::<String>())
            .find(|piece| out.contains(piece.as_str()))
    }

    #[test]
    fn every_rule_compiles_has_a_unique_id_and_a_fake() {
        let ids: Vec<&str> = RULES.iter().map(|rule| rule.id).collect();
        assert_eq!(ids, EXPECTED);
        assert!(compile(RULES).is_some());
        let g = Gen::new(1);
        for (n, id) in EXPECTED.iter().enumerate() {
            assert!(!EXPECTED[..n].contains(id), "{id}");
            let (planted, secret) = fake(id, &g);
            assert!(secret.chars().count() >= 8 && planted.contains(&secret), "{id}");
        }
    }

    #[test]
    fn fr23_no_listed_format_survives_in_any_context() {
        // Property test for "a format on the rule list SHALL NOT be persisted":
        // 55 rules, 8 contexts, 40 generated secrets each.
        for rule in EXPECTED {
            for seed in 0..40u64 {
                let g = Gen::new(seed * 1000 + 7);
                let (planted, secret) = fake(rule, &g);
                for input in contexts(&planted) {
                    let (out, counts) = text_of(&input);
                    assert!(leaks(&out, &secret).is_none(), "{rule} seed {seed}: {input:?} -> {out:?}");
                    assert!(out.contains(REDACTED), "{rule} seed {seed}: {input:?}");
                    assert!(!counts.is_empty(), "{rule} seed {seed}");
                }
                // Alone, the rule's own entry is the one that counts it.
                let (_, counts) = text_of(&planted);
                assert!(counts.iter().any(|(id, n)| *id == rule && *n >= 1), "{rule} seed {seed}: {counts:?}");
            }
        }
    }

    #[test]
    fn fr23_a_listed_secret_inside_another_is_removed_whole() {
        // Review of PR #140 (R3-1): rules used to run one after another on
        // text earlier rules had rewritten, so a vendor rule could cut a JWT
        // or a Bearer credential in two and leave the rest. Here every
        // vendor fake that fits is planted inside a JWT's payload, inside its
        // signature, and inside a Bearer token, and none of the outer secret
        // may survive.
        const B64TOKEN: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~+/";
        let outer = ["pem-private-key", "jwt", "authorization-header", "url-password", "secret-assignment", "slack-webhook", "discord-webhook"];
        let mut planted = 0;
        for rule in EXPECTED.iter().filter(|id| !outer.contains(id)) {
            for seed in 0..20u64 {
                let g = Gen::new(seed * 77 + 3);
                let (_, inner) = fake(rule, &g);
                if inner.chars().all(|c| URLSAFE.contains(c)) {
                    let (a, b, sig) = (g.text(URLSAFE, 30), g.text(URLSAFE, 30), g.text(URLSAFE, 43));
                    for jwt in [
                        format!("eyJ{}.eyJ{a}{inner}-{b}.{sig}", g.text(URLSAFE, 30)),
                        format!("eyJ{}.eyJ{a}.{b}{inner}{sig}", g.text(URLSAFE, 30)),
                    ] {
                        planted += 1;
                        let out = text_of(&format!("token={jwt}")).0;
                        assert!(leaks(&out, &jwt).is_none(), "{rule} seed {seed}: {out:?}");
                    }
                }
                if inner.chars().all(|c| B64TOKEN.contains(c)) {
                    let bearer = format!("{}{inner}{}", g.text(B64TOKEN, 20), g.text(B64TOKEN, 20));
                    planted += 1;
                    let out = text_of(&format!("\"Authorization\": \"Bearer {bearer}\"")).0;
                    assert!(leaks(&out, &bearer).is_none(), "{rule} seed {seed}: {out:?}");
                }
            }
        }
        assert!(planted >= 1000, "{planted}");
        // Two spans that start at the same byte, the shorter first: the merge
        // keeps the longer, so the value's tail goes too.
        let value = format!("{}{}-tail-of-the-value", "AKIA", "Q".repeat(16));
        assert_eq!(text_of(&format!("API_KEY={value}")).0, "API_KEY=[REDACTED]");
        // Random tokens of the shapes the review measured (286 of 200,000
        // JWTs leaked before the fix): none may leak.
        let g = Gen::new(140);
        for _ in 0..3000 {
            let payload = g.text(URLSAFE, 100 + g.below(400));
            let sig = g.text(URLSAFE, [43, 86, 342][g.below(3)]);
            let jwt = format!("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJ{payload}.{sig}");
            assert!(leaks(&text_of(&jwt).0, &jwt[37..]).is_none(), "{jwt}");
            let bearer = g.text(B64TOKEN, 64);
            let out = text_of(&format!("Authorization: Bearer {bearer}")).0;
            assert!(leaks(&out, &bearer).is_none(), "{bearer}");
        }
    }

    #[test]
    fn near_misses_come_back_byte_for_byte() {
        let g = Gen::new(42);
        let mut near: Vec<String> = vec![
            g.text(LOWER_HEX, 40),                                    // a git commit id
            g.text(LOWER_HEX, 64),                                    // a SHA-256 digest
            format!("sha256:{}", g.text(LOWER_HEX, 64)),              // an image digest
            format!("sha512-{}==", g.text(BASE64, 86)),               // a lockfile integrity hash
            "550e8400-e29b-41d4-a716-446655440000".to_string(),       // a UUID
            g.text(BASE64, 120),                                      // a base64 blob
            "git@github.com:owner/repo.git".to_string(),
            "ssh://git@github.com/owner/repo".to_string(),
            "http://localhost:8080/path?q=1#top".to_string(),
            "https://example.com/a/b.html".to_string(),
            "/Users/someone/Projects/app/src/main.rs:42:7".to_string(),
            "npm_config_cache npm_package_name hf_hub_download glc_init".to_string(),
            "the password is in the vault; rotate the token tomorrow".to_string(),
            "-----BEGIN PUBLIC KEY-----\nMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE\n-----END PUBLIC KEY-----".to_string(),
            "pk_live_and pk_test_ keys are publishable".to_string(),
            "use syn::token::Comma; if token == other { Token => 1 }".to_string(),
            REDACTED.to_string(),
        ];
        near.push(format!("eyJ{}", g.text(URLSAFE, 40)));             // one base64url part, not a JWT
        for input in near {
            let (out, counts) = text_of(&input);
            assert_eq!(out, input);
            assert!(counts.is_empty(), "{input:?}: {counts:?}");
        }
    }

    #[test]
    fn the_name_user_and_scheme_before_a_secret_stay() {
        for (input, output) in [
            ("DB_PASSWORD=hunter22", "DB_PASSWORD=[REDACTED]"),
            ("\"api_key\": \"k-123456\",", "\"api_key\": \"[REDACTED]\","),
            ("secret_token: 'abc def'", "secret_token: '[REDACTED]'"),
            ("postgres://app:pa55word@db.local:5432/x", "postgres://app:[REDACTED]@db.local:5432/x"),
            ("curl -H 'Authorization: Bearer abc.def-123'", "curl -H 'Authorization: Bearer [REDACTED]'"),
            ("https://discord.com/api/webhooks/123/abcDEF_123-x", "https://discord.com/api/webhooks/123/[REDACTED]"),
            ("{\"Authorization\": \"Bearer abc.def-123\"}", "{\"Authorization\": \"Bearer [REDACTED]\"}"),
            ("password := \"hunter22\"", "password := \"[REDACTED]\""),
            ("API_KEY=x1 middle words PASSWORD=y2 end", "API_KEY=[REDACTED] middle words PASSWORD=[REDACTED] end"),
        ] {
            assert_eq!(text_of(input).0, output);
        }
    }

    #[test]
    fn redact_is_idempotent_and_returns_unmatched_text_unchanged() {
        // Property tests: redact(redact(x)) == redact(x); text with no
        // `:`, `=`, `_`, `-`, digit, or capital letter, no word `bearer`
        // before a run of 20 or more letters, and no `password '…'`,
        // `identified by '…'` or `.netrc` entry, comes back unchanged.
        for seed in 0..300u64 {
            let g = Gen::new(seed + 900_000);
            let mut input = String::new();
            for _ in 0..1 + g.below(6) {
                let rule = EXPECTED[g.below(EXPECTED.len())];
                let (planted, _) = fake(rule, &g);
                input.push_str(&g.text("abc def\n.,", 1 + g.below(30)));
                input.push_str(&planted);
            }
            let (once, _) = text_of(&input);
            let (twice, _) = text_of(&once);
            assert_eq!(twice, once, "seed {seed}");
            let plain = g.text("abcdefghijklmnopqrstuvwxyz \n.,;!?()'\"", 1 + g.below(400));
            assert_eq!(text_of(&plain), (plain.clone(), vec![]), "seed {seed}");
        }
    }

    #[test]
    fn private_blocks_never_survive_and_an_unclosed_tag_drops_the_rest() {
        for seed in 0..200u64 {
            let g = Gen::new(seed + 500_000);
            let before = g.text("abcdefgh \n", 1 + g.below(40));
            let hidden = format!("q{}", g.text("ijklmnop", 12 + g.below(40)));
            let after = g.text("abcdefgh \n", 1 + g.below(40));
            let input = format!("{before}<private>{hidden}</private>{after}");
            assert_eq!(text_of(&input), (format!("{before} {after}"), vec![("private-tag", 1)]), "seed {seed}");
            let unclosed = format!("{before}<private>{hidden}</private{after}");
            assert_eq!(text_of(&unclosed), (format!("{before} "), vec![("private-tag", 1)]), "seed {seed}");
        }
        // The tags are case-sensitive, and two blocks are two.
        assert_eq!(text_of("a <PRIVATE>b</PRIVATE> c").0, "a <PRIVATE>b</PRIVATE> c");
        assert_eq!(text_of("a<private>b</private>c<private>d</private>e"), ("a c e".to_string(), vec![("private-tag", 2)]));
    }

    #[test]
    fn a_text_over_one_mebibyte_is_withheld_whole() {
        assert_eq!(REDACT_SCAN_MAX_BYTES, 1_048_576);
        let full = "a".repeat(REDACT_SCAN_MAX_BYTES);
        assert_eq!(text_of(&full).0.len(), REDACT_SCAN_MAX_BYTES);
        let over = format!("{full}b");
        assert_eq!(redact(&over), Redacted::Withheld(Withheld::TooLarge));
        let g = Gen::new(3);
        let (planted, _) = fake("github-token", &g);
        let big = format!("{planted} {}", "x".repeat(2 * REDACT_SCAN_MAX_BYTES));
        assert_eq!(redact(&big), Redacted::Withheld(Withheld::TooLarge));
        assert_eq!(Withheld::TooLarge.as_text(), "too_large");
    }

    #[test]
    fn rules_that_cannot_compile_withhold_the_text() {
        let broken = compile(&[Rule { id: "broken", pattern: "(" }]);
        assert!(broken.is_none());
        assert_eq!(redact_with("PASSWORD=hunter22", broken.as_deref()), Redacted::Withheld(Withheld::ScanError));
        assert_eq!(redact_with("", broken.as_deref()), Redacted::Withheld(Withheld::ScanError));
        assert_eq!(Withheld::ScanError.as_text(), "scan_error");
    }

    #[test]
    fn recall_on_the_fixture_set() {
        // In-list: every rule, 8 contexts, 40 secrets each. Must be 1.0.
        let (mut planted_n, mut caught) = (0, 0);
        for rule in EXPECTED {
            for seed in 0..40u64 {
                let g = Gen::new(seed * 1000 + 7);
                let (planted, secret) = fake(rule, &g);
                for input in contexts(&planted) {
                    planted_n += 1;
                    if leaks(&text_of(&input).0, &secret).is_none() {
                        caught += 1;
                    }
                }
            }
        }
        assert_eq!((caught, planted_n), (17_600, 17_600));
        // Out of list: secrets in forms the list does not name. Published,
        // pinned so a change shows, and not a goal.
        let g = Gen::new(77);
        let gh = format!("ghp_{}", g.text(ALNUM, 36));
        let b64: String = {
            let bytes = gh.as_bytes();
            let mut out = String::new();
            for chunk in bytes.chunks(3) {
                let n = chunk.iter().fold(0u32, |acc, b| (acc << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
                for i in 0..=chunk.len() {
                    out.push(BASE64.as_bytes()[((n >> (18 - 6 * i)) & 63) as usize] as char);
                }
            }
            out
        };
        let hex: String = gh.bytes().map(|b| format!("{b:02x}")).collect();
        let out_of_list: Vec<(&str, String, String)> = vec![
            ("prose password", "my password is hunter2xyz, keep it".into(), "hunter2xyz".into()),
            ("unknown vendor", format!("acme_live_{}", g.text(ALNUM, 32)), "acme_live_".into()),
            ("base64 of a token", b64.clone(), b64.clone()),
            ("hex of a token", hex.clone(), hex.clone()),
            ("token split over two lines", format!("{}\n{}", &gh[..20], &gh[20..]), gh[4..20].to_string()),
            ("unlisted prefix GOCSPX-", format!("GOCSPX-{}", g.text(URLSAFE, 28)), "GOCSPX-".into()),
            ("short env name", "MY_APP_PW=s3cr3tvalue".into(), "s3cr3tvalue".into()),
            ("unlisted prefix behind a secret name", format!("CLIENT_SECRET=GOCSPX-{}", g.text(URLSAFE, 60)), "GOCSPX-".into()),
            ("password in a URL query", format!("https://x.test/login?user=a&pw={}", g.text(ALNUM, 16)), "&pw=".into()),
        ];
        let caught_out: Vec<&str> = out_of_list
            .iter()
            .filter(|(_, input, mark)| !text_of(input).0.contains(mark.as_str()))
            .map(|(label, _, _)| *label)
            .collect();
        eprintln!("in-list recall {caught}/{planted_n}; out-of-list caught {caught_out:?} of {}", out_of_list.len());
        assert_eq!(caught_out, vec!["unlisted prefix behind a secret name"]);
    }

    #[test]
    fn f51_3a_a_second_pass_may_drop_what_follows_a_merged_bare_value() {
        // Issue #230, one case of the class named at `REDACTED`: an
        // exception to "`redact` of its own output changes nothing". A bare
        // `secret-assignment` value stops at the space inside a PEM BEGIN
        // line; the PEM span runs past it, so the merged span ends where no
        // bare value would. On the second pass the bare value is
        // `[REDACTED].` and the `.` goes with it. No part of a secret
        // survives either pass; the third pass changes nothing.
        let g = Gen::new(230);
        let block = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----", g.text(BASE64, 64));
        let (once, _) = text_of(&format!("credentials=abc{block}.,x"));
        assert_eq!(once, "credentials=[REDACTED].,x");
        let (twice, _) = text_of(&once);
        assert_eq!(twice, "credentials=[REDACTED],x");
        assert_eq!(text_of(&twice).0, twice);
    }

    #[test]
    fn f51_3a_a_second_pass_may_drop_kept_text_around_a_merged_url_password() {
        // Issue #230, a second case of the same class. The space and newline
        // inside the PEM block stop a `url-password` password, so on the first
        // pass only the PEM span goes and `abc` and `tail` stay. On the second
        // pass the password is `abc[REDACTED]tail` and all of it goes. The
        // second pass only removes more; the third pass changes nothing.
        let g = Gen::new(231);
        let block = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----", g.text(BASE64, 64));
        let (once, _) = text_of(&format!("https://u:abc{block}tail@host"));
        assert_eq!(once, "https://u:abc[REDACTED]tail@host");
        let (twice, _) = text_of(&once);
        assert_eq!(twice, "https://u:[REDACTED]@host");
        assert_eq!(text_of(&twice).0, twice);
    }

    #[test]
    fn f51_3b_tokens_run_together_leave_nothing_of_any_of_them() {
        // Issue #231: fakes with no space between them. Mixtures of 2 to 6
        // fakes, each after a glue string from one of four alphabets (none,
        // the review's "abc def\n.,", letters and digits, punctuation),
        // 1,000 mixtures each. No 8 characters in a row of any fake may
        // survive, unless the same 8 characters are also in the input
        // outside that fake.
        for (alphabet, longest) in [("", 0), ("abc def\n.,", 30), ("xyz019", 3), (".,:;=_-/", 3)] {
            for seed in 0..1000u64 {
                let g = Gen::new(seed + 231_000);
                let mut input = String::new();
                let mut planted = Vec::new();
                for _ in 0..2 + g.below(5) {
                    let rule = EXPECTED[g.below(EXPECTED.len())];
                    let (text, secret) = fake(rule, &g);
                    if longest > 0 {
                        input.push_str(&g.text(alphabet, g.below(longest + 1)));
                    }
                    planted.push((rule, secret, input.len()..input.len() + text.len()));
                    input.push_str(&text);
                }
                let out = text_of(&input).0;
                for (rule, secret, range) in planted {
                    if let Some(piece) = leaks(&out, &secret) {
                        let mut elsewhere = input.clone();
                        elsewhere.replace_range(range, " ");
                        assert!(elsewhere.contains(piece.as_str()), "{rule} seed {seed} {alphabet:?}: {piece:?} survives in {out:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn f51_3b_a_match_inside_an_earlier_one_is_found() {
        let g = Gen::new(199);
        // Issue #199: the first match's quoted value holds a secret-word
        // name and its `:`, so the real value after it starts inside that
        // match.
        let value = g.text(ALNUM, 24);
        let (sb, _) = fake("supabase-secret-key", &g);
        for input in [format!("api_key=\"(credentials: \"{value}\""), format!("{sb}api_key=\"(credentials: \"{value}\"")] {
            let out = text_of(&input).0;
            assert!(leaks(&out, &value).is_none(), "{input:?} -> {out:?}");
        }
        // Issue #231's two shapes: the second token starts inside the first
        // match, and its body goes too.
        let (a, b) = (format!("npm_{}", g.text(ALNUM, 36)), format!("npm_{}", g.text(ALNUM, 36)));
        assert_eq!(text_of(&format!("{a}x{b} done")).0, "[REDACTED] done");
        // Each secret is counted once, however many matches find it again
        // from further in.
        assert_eq!(text_of(&format!("{a}x{b} done")).1, vec![("npm-token", 2)]);
        assert_eq!(text_of("MY_SECRET_TOKEN=abc123def").1, vec![("secret-assignment", 1)]);
        assert_eq!(text_of("https://user:hunter2xyz@db.example.test/x").1, vec![("url-password", 1)]);
        let jwt = |g: &Gen| format!("eyJ{}.eyJ{}.{}", g.text(URLSAFE, 36), g.text(URLSAFE, 60), g.text(URLSAFE, 43));
        let (j1, j2) = (jwt(&g), jwt(&g));
        assert_eq!(text_of(&format!("{j1}x{j2} done")).0, "[REDACTED] done");
        // A name that starts with a two-byte letter (`ſ` folds to `s`) and
        // text with two-byte letters near a match: the search starts again
        // inside a character without a panic, and the value still goes.
        let wide = "é".repeat(700);
        assert_eq!(text_of(&format!("{wide}ſecret={a}x{b} {wide}")).0, format!("{wide}ſecret=[REDACTED] {wide}"));
        // PR #246 review: a second token wholly inside the first match (the
        // `ghs_` body takes `_`, so both are one run) ends where that match
        // ends, so it is not counted on its own.
        let (c, d) = (format!("ghs_{}", g.text(ALNUM, 40)), format!("ghs_{}", g.text(ALNUM, 40)));
        assert_eq!(text_of(&format!("{c}{d} done")), ("[REDACTED] done".to_string(), vec![("github-token", 1)]));
    }

    #[test]
    fn f51_3b_nested_matches_are_searched_in_bounded_time() {
        // Searching again from inside each match must not search the rest
        // of the text once per match. Without the `RESCAN_BYTES` bound each
        // of these 16 KiB texts takes many seconds.
        for (unit, tail) in [("password=", "x"), ("ghs_", "x"), ("eyJ", ".eyJa.b")] {
            let input = format!("{}{tail}", unit.repeat(16 * 1024 / unit.len()));
            let started = std::time::Instant::now();
            let out = text_of(&input).0;
            assert!(started.elapsed() < std::time::Duration::from_secs(5), "{unit}: {:?}", started.elapsed());
            assert!(out.len() <= 19, "{unit}: {} bytes left", out.len());
        }
    }

    #[test]
    fn f51_3b_runs_just_over_the_window_are_searched_in_bounded_time() {
        // PR #246 review, finding 1: a `secret-assignment` or `url-password`
        // match can start at every byte of a name or scheme run. Searching
        // again from each of those bytes of a run just over `RESCAN_BYTES`
        // costs a search to the run's end per byte; 256 KiB of such runs
        // took over a minute in a debug build. Searching again from the
        // secret's start takes well under a second.
        for (tail, gone) in [("_token=x ", "_token=[REDACTED] "), ("://u:p@ ", "://u:[REDACTED]@ ")] {
            let unit = format!("{}{tail}", "a".repeat(1030));
            let input = unit.repeat(256 * 1024 / unit.len());
            let started = std::time::Instant::now();
            let out = text_of(&input).0;
            assert!(started.elapsed() < std::time::Duration::from_secs(5), "{tail:?}: {:?}", started.elapsed());
            assert!(out == input.replace(tail, gone), "{tail:?}: the output is not the input with each value replaced");
        }
    }

    #[test]
    fn f51_3b_no_rule_matches_the_empty_text() {
        // PR #246 review, N3: the search starts again one byte after each
        // match's start, so a rule that matched the empty text at the end
        // would move the search past the end. No listed rule matches the
        // empty text, and a test-only rule that does still ends the search.
        for (id, regex) in compile(RULES).expect("the rules compile") {
            assert!(!regex.is_match(""), "{id} matches the empty text");
        }
        assert_eq!(text_of(""), (String::new(), vec![]));
        // The test-only rule `x*` matches the empty text at every character
        // boundary, the end included, and the search stops one byte past
        // the end. Each empty match becomes one `REDACTED`. The match at 0
        // is not counted (it ends where counting starts), so `abc` counts
        // 3: the boundaries at 1 and 2 and the end. Stopping at the end
        // instead of past it would drop the last match.
        let empty = compile(&[Rule { id: "empty", pattern: "x*" }]).expect("compiles");
        for (text, out, n) in [("", "[REDACTED]", 0), ("abc", "[REDACTED]a[REDACTED]b[REDACTED]c[REDACTED]", 3), ("é", "[REDACTED]é[REDACTED]", 1)] {
            let counts = if n > 0 { vec![("empty", n)] } else { vec![] };
            assert_eq!(redact_with(text, Some(&empty)), Redacted::Text { text: out.to_string(), counts }, "{text:?}");
        }
    }

    #[test]
    fn f51_3b_starting_at_the_secret_finds_what_starting_before_it_finds() {
        // PR #246 review, N1: `redact` starts the next search no earlier
        // than the current match's secret. That is right only while, in
        // every rule with a named group, a match that starts before the
        // secret finds the same secret or none. This test runs the loop
        // without that term and asks for the same text and counts, on glued
        // and nested layouts of the seven rules with a named group.
        fn without_the_term(text: &str, rules: &[(&'static str, regex::Regex)]) -> (String, Vec<(&'static str, usize)>) {
            let (mut counts, mut spans) = (Vec::new(), Vec::new());
            for (id, regex) in rules {
                let (mut found, mut at, mut reach, mut counted_to) = (0, 0, 0, 0);
                while let Some(caps) = regex.captures_at(text, at) {
                    let whole = caps.get(0).expect("group 0 is the match");
                    let secret = ["s", "t", "u"].iter().find_map(|name| caps.name(name)).unwrap_or(whole);
                    spans.push((secret.start(), secret.end()));
                    if secret.end() > counted_to {
                        found += 1;
                        counted_to = secret.end();
                    }
                    reach = reach.max(whole.end());
                    at = (whole.start() + 1).max(reach.saturating_sub(super::RESCAN_BYTES));
                }
                if found > 0 {
                    counts.push((*id, found));
                }
            }
            spans.sort_unstable();
            let (mut out, mut kept_to) = (String::new(), 0);
            let mut open: Option<(usize, usize)> = None;
            for (start, end) in spans {
                match open {
                    Some((from, to)) if start <= to => open = Some((from, to.max(end))),
                    _ => {
                        if let Some((from, to)) = open {
                            out.push_str(&text[kept_to..from]);
                            out.push_str(REDACTED);
                            kept_to = to;
                        }
                        open = Some((start, end));
                    }
                }
            }
            if let Some((from, to)) = open {
                out.push_str(&text[kept_to..from]);
                out.push_str(REDACTED);
                kept_to = to;
            }
            out.push_str(&text[kept_to..]);
            (out, counts)
        }
        let rules = compile(RULES).expect("the rules compile");
        let piece = |g: &Gen| {
            let (v, w) = (g.text(ALNUM, 12), g.text(ALNUM, 8));
            match g.below(22) {
                0 => format!("hooks.slack.com/services/{v}/{w}"),
                1 => format!("hooks.slack.com/services/hooks.slack.com/services/{v}"),
                2 => format!("discord.com/api/webhooks/{}/{v}", g.text("0123456789", 6)),
                3 => format!("discordapp.com/api/v10/webhooks/1/discord.com/api/webhooks/2/{v}"),
                4 => format!("Authorization: Bearer {v}"),
                5 => format!("proxy-authorization:\ttoken Proxy-Authorization: Basic {v}"),
                6 => format!("Authorization: Bearer {w}proxy-authorization: bearer {v}"),
                7 => format!("https://{w}:{v}@host"),
                8 => format!("a://b://{w}:c://d:{v}@"),
                9 => format!("x://user:pa://ss{v}@h"),
                10 => format!("MY_SECRET_TOKEN={v}"),
                11 => format!("api_key=\"(credentials: \"{v}\""),
                12 => format!("ſecret_passwordK\t:\t'{v}'"),
                // The next match starts exactly at the earlier match's secret.
                13 => format!("Authorization: Bearer Authorization: Bearer {v}"),
                14 => format!("token=\"password: \"{v}\""),
                15 => format!("api_key='secret='{v}'"),
                16 => format!("Bearer {v}{w}"),
                17 => format!("bearer Bearer {v}{w}"),
                18 => format!("a_key={v}{w}7"),
                19 => format!("a_key=b_key={v}{w}7"),
                20 => format!("a_key={v}.{w}7."),
                _ => format!("{w}token  =  {v}"),
            }
        };
        let glue = ["", "", " ", "\t", "x", "_", ":", "=", "\"", "é", "ſ", "://", "@", "Bearer "];
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..3000u64 {
            let g = Gen::new(seed + 246_000);
            let mut input = String::new();
            for _ in 0..2 + g.below(5) {
                input.push_str(glue[g.below(glue.len())]);
                input.push_str(&piece(&g));
            }
            let (text, counts) = text_of(&input);
            seen.extend(counts.iter().map(|(id, _)| *id));
            assert_eq!((text, counts), without_the_term(&input, &rules), "seed {seed}: {input:?}");
        }
        for id in ["slack-webhook", "discord-webhook", "authorization-header", "bearer-token", "url-password", "secret-assignment", "key-assignment"] {
            assert!(seen.contains(id), "{id} never matched");
        }
    }

    #[test]
    fn f51_3c_token_counts_and_tokenizers_are_not_secret_names() {
        // Issue #234: a name whose only secret word is the plural `tokens`
        // (no letter after it) or `tokeniz…` keeps its value.
        for input in [
            "{\"input_tokens\": 1234, \"output_tokens\": 567, \"max_tokens\": 4096}",
            "usage: cache_read_input_tokens=0 total_tokens=1801",
            "tokens: set[str]",
            "tokenizer = AutoTokenizer.from_pretrained(\"gpt2\")",
            "TOKENIZERS_PARALLELISM=false",
            "tokens.github=abc123def",
            "tokens2=abc123def",
            "tokens9=abc123def",
            "tokens_used=4096",
            "tokens_count=4096 tokens_enabled=true",
            // The cost, pinned: a plural secret name keeps its value (owner
            // decisions 3).
            "AUTH_TOKENS=abc123def",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
        // Every other name that holds `token` still loses its value.
        for (input, output) in [
            ("AUTH_TOKEN=abc123def", "AUTH_TOKEN=[REDACTED]"),
            ("\"access_token\": \"abc123def\"", "\"access_token\": \"[REDACTED]\""),
            ("tokenId: abc123def", "tokenId: [REDACTED]"),
            ("token_secret='abc123def'", "token_secret='[REDACTED]'"),
            ("x-auth-token: abc123def", "x-auth-token: [REDACTED]"),
            ("tokens_secret=abc123def", "tokens_secret=[REDACTED]"),
            ("TOKEN=abc123def", "TOKEN=[REDACTED]"),
            ("TOKEN_PROD=abc123def", "TOKEN_PROD=[REDACTED]"),
            ("token2: abc123def", "token2: [REDACTED]"),
            ("token.github: abc123def", "token.github: [REDACTED]"),
            ("token-file=abc123def", "token-file=[REDACTED]"),
            ("tokenValue=abc123def", "tokenValue=[REDACTED]"),
            ("tokeni=abc123def", "tokeni=[REDACTED]"),
            // `s` and then a letter is not a plural.
            ("jwtTokenSigningKey=abc123def", "jwtTokenSigningKey=[REDACTED]"),
            ("tokenSalt: abc123def", "tokenSalt: [REDACTED]"),
            ("tokenStore=abc123def", "tokenStore=[REDACTED]"),
            ("TOKENSTORE=abc123def", "TOKENSTORE=[REDACTED]"),
            // Each entry of each character class after `token`.
            ("tokenAuth=x tokenBody=x tokenCache=x tokenData=x tokenEnv=x tokenFile=x tokenGrant=x tokenHash=x tokenJob=x tokenKey=x tokenList=x tokenMap=x tokenName=x tokenOwner=x tokenPath=x tokenQuery=x tokenRef=x tokenType=x tokenUrl=x tokenValue=x tokenWeb=x tokenXml=x tokenYaml=x tokenZone=x", "tokenAuth=[REDACTED] tokenBody=[REDACTED] tokenCache=[REDACTED] tokenData=[REDACTED] tokenEnv=[REDACTED] tokenFile=[REDACTED] tokenGrant=[REDACTED] tokenHash=[REDACTED] tokenJob=[REDACTED] tokenKey=[REDACTED] tokenList=[REDACTED] tokenMap=[REDACTED] tokenName=[REDACTED] tokenOwner=[REDACTED] tokenPath=[REDACTED] tokenQuery=[REDACTED] tokenRef=[REDACTED] tokenType=[REDACTED] tokenUrl=[REDACTED] tokenValue=[REDACTED] tokenWeb=[REDACTED] tokenXml=[REDACTED] tokenYaml=[REDACTED] tokenZone=[REDACTED]"),
            ("tokenIssuer=x1 tokenIv=x2 tokenI0=x3 tokenI5=x4 tokenI9=x5 tokenI_x=x6 tokenI.x=x7 tokenI-x=x8", "tokenIssuer=[REDACTED] tokenIv=[REDACTED] tokenI0=[REDACTED] tokenI5=[REDACTED] tokenI9=[REDACTED] tokenI_x=[REDACTED] tokenI.x=[REDACTED] tokenI-x=[REDACTED]"),
            ("tokenAz=x1 tokenaZ=x2 tokena0=x3 tokena5=x4 tokena9=x5 tokena_=x6 tokena.=x7 tokena-=x8", "tokenAz=[REDACTED] tokenaZ=[REDACTED] tokena0=[REDACTED] tokena5=[REDACTED] tokena9=[REDACTED] tokena_=[REDACTED] tokena.=[REDACTED] tokena-=[REDACTED]"),
            ("tokenSync=x1 tokensZ=x2", "tokenSync=[REDACTED] tokensZ=[REDACTED]"),
        ] {
            assert_eq!(text_of(input).0, output, "{input:?}");
        }
    }

    /// Not a test. One fake for each form F-51.3d adds (issue #233), built
    /// at test time like `fake`: 0 a Google `ya29.` access token, 1 a Slack
    /// workflow trigger URL, 2 to 6 the Authorization header as a call's two
    /// arguments, as a Postman header on one line and pretty-printed, in
    /// backticks, and with the `ApiKey` or `DPoP` scheme. Returns the text
    /// to plant, the part that must not survive, and the rule that counts it.
    fn fake_f51_3d(form: usize, g: &Gen) -> (String, String, &'static str) {
        const B64TOKEN: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~+/";
        match form {
            0 => {
                let t = format!("ya29.{}", g.body("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-", 51));
                (t.clone(), t, "google-api-key")
            }
            1 => {
                let path = format!("T{}/{}/{}", g.text(UPPER, 10), g.text("0123456789", 13), g.text(LOWER_HEX, 31));
                (format!("https://hooks.slack.com/triggers/{path}"), path, "slack-webhook")
            }
            _ => {
                let secret = g.body(B64TOKEN, 20);
                let scheme = ["Bearer", "Basic", "token", "Bot", "ApiKey", "DPoP"][g.below(6)];
                let line = match form {
                    2 => format!("req.Header.Set(\"Authorization\", \"{scheme} {secret}\")"),
                    3 => format!("{{\"key\": \"Authorization\", \"value\": \"{scheme} {secret}\"}}"),
                    4 => format!("{{\n  \"key\": \"Authorization\",\n  \"value\": \"{scheme} {secret}\",\n  \"type\": \"text\"\n}}"),
                    5 => format!("headers: {{ Authorization: `{scheme} {secret}` }}"),
                    _ => format!("Authorization: {} {secret}", ["ApiKey", "DPoP", "apikey", "dpop"][g.below(4)]),
                };
                (line, secret, "authorization-header")
            }
        }
    }

    #[test]
    fn f51_3d_the_added_forms_do_not_survive_in_any_context() {
        // Property test, as `fr23_no_listed_format_survives_in_any_context`
        // for the seven forms F-51.3d adds: 40 fakes each, 8 contexts.
        for form in 0..7 {
            for seed in 0..40u64 {
                let g = Gen::new(seed * 1000 + 233);
                let (planted, secret, rule) = fake_f51_3d(form, &g);
                for input in contexts(&planted) {
                    let (out, counts) = text_of(&input);
                    assert!(leaks(&out, &secret).is_none(), "form {form} seed {seed}: {input:?} -> {out:?}");
                    assert!(out.contains(REDACTED), "form {form} seed {seed}: {input:?}");
                    assert!(!counts.is_empty(), "form {form} seed {seed}");
                }
                let (_, counts) = text_of(&planted);
                assert!(counts.iter().any(|(id, n)| *id == rule && *n >= 1), "form {form} seed {seed}: {counts:?}");
            }
        }
        // The shortest `ya29.` token the rule takes: 20 characters after the dot.
        let shortest = format!("ya29.{}", "Ab1-_".repeat(4));
        assert_eq!(text_of(&shortest), (REDACTED.to_string(), vec![("google-api-key", 1)]));
    }

    #[test]
    fn f51_3d_the_header_words_stay_and_code_without_a_secret_comes_back() {
        for (input, output) in [
            ("req.Header.Set(\"Authorization\", \"Bearer abc.def-123\")", "req.Header.Set(\"Authorization\", \"Bearer [REDACTED]\")"),
            ("{\"key\": \"Authorization\", \"value\": \"Bearer abc.def-123\"}", "{\"key\": \"Authorization\", \"value\": \"Bearer [REDACTED]\"}"),
            ("headers: { Authorization: `Bearer abc.def-123` }", "headers: { Authorization: `Bearer [REDACTED]` }"),
            ("curl -H \"Authorization: ApiKey abc.def-123==\"", "curl -H \"Authorization: ApiKey [REDACTED]\""),
            // Each quote, backtick, and spacing the call and Postman forms allow.
            ("`Authorization`: `Bearer abc.def-123`", "`Authorization`: `Bearer [REDACTED]`"),
            ("headers.set(`Authorization`, `Bearer abc.def-123`)", "headers.set(`Authorization`, `Bearer [REDACTED]`)"),
            ("->withHeader('Authorization', 'Bearer abc.def-123')", "->withHeader('Authorization', 'Bearer [REDACTED]')"),
            ("req.Header.Set(\"Authorization\",\"Bearer abc.def-123\")", "req.Header.Set(\"Authorization\",\"Bearer [REDACTED]\")"),
            ("{\"key\" : \"Authorization\" , \"value\" : \"Bearer abc.def-123\"}", "{\"key\" : \"Authorization\" , \"value\" : \"Bearer [REDACTED]\"}"),
            ("{ key: 'Authorization', value: 'Bearer abc.def-123' }", "{ key: 'Authorization', value: 'Bearer [REDACTED]' }"),
            ("{'key': 'Authorization', 'value': 'Bearer abc.def-123'}", "{'key': 'Authorization', 'value': 'Bearer [REDACTED]'}"),
            // A Windows line break after the comma, and a tab before it.
            ("{\r\n  \"key\": \"Authorization\",\r\n  \"value\": \"Bearer abc.def-123\"\r\n}", "{\r\n  \"key\": \"Authorization\",\r\n  \"value\": \"Bearer [REDACTED]\"\r\n}"),
            ("g.set(\"Authorization\"\t, \"Bearer abc.def-123\")", "g.set(\"Authorization\"\t, \"Bearer [REDACTED]\")"),
        ] {
            assert_eq!(text_of(input).0, output);
        }
        // No secret in the text, so nothing to remove: a token joined on at
        // run time, a template with a variable, prose with a comma, a short
        // `ya29.` word, and a trigger URL with no path.
        for input in [
            "req.Header.Set(\"Authorization\", \"Bearer \"+token)",
            "headers: { Authorization: `Bearer ${token}` }",
            "the authorization, bearer tokens and basic auth are explained below",
            "the ya29.short prefix",
            "post to https://hooks.slack.com/triggers to start it",
            // A key other than `value` after the name is not the header's value.
            "{\"name\": \"Authorization\", \"description\": \"Bearer token for the API\"}",
            // A scheme word with no credential after it, and a template
            // placeholder where a credential would be, for the two schemes
            // F-51.3d adds.
            "{\"Authorization\": \"DPoP\"}",
            "Authorization: `ApiKey ${key}`",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
        // `ya29` without its dot, and one character short of the 20 the rule
        // takes after it.
        for input in [format!("ya29_{}", "Ab1-_".repeat(5)), format!("ya29.{}", &"Ab1-_".repeat(4)[..19])] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f51_12_a_bare_bearer_token_goes_and_the_word_stays() {
        // A made-up 40-character `b64token`, every character class in it.
        let token = format!("{}Gh56Ij78", "AbCd1234._~+/-Ef".repeat(2));
        for (input, output) in [
            (format!("curl -s -H @h.txt Bearer {token} https://api.example.test"), "curl -s -H @h.txt Bearer [REDACTED] https://api.example.test".to_string()),
            (format!("log: bearer {token}== sent"), "log: bearer [REDACTED] sent".to_string()),
            (format!("BEARER\t{token}"), "BEARER\t[REDACTED]".to_string()),
            (format!("(Bearer  {token})"), "(Bearer  [REDACTED])".to_string()),
            // The shortest token the rule takes: 20 characters.
            (format!("Bearer {}", &token[..20]), "Bearer [REDACTED]".to_string()),
            // A known false hit, pinned so a change shows: 20 letters.
            ("bearer internationalization".to_string(), "bearer [REDACTED]".to_string()),
            // So are a path and a phrase with `/` in it.
            ("the bearer /usr/local/share/applications/thing".to_string(), "the bearer [REDACTED]".to_string()),
            ("Bearer authentication/authorization flow".to_string(), "Bearer [REDACTED] flow".to_string()),
        ] {
            assert_eq!(text_of(&input), (output.clone(), vec![("bearer-token", 1)]), "{input:?}");
            assert_eq!(text_of(&output).0, output, "a second pass: {input:?}");
        }
        // After an `Authorization` name both header rules catch the one span,
        // and `counts` names both.
        assert_eq!(
            text_of(&format!("Authorization: Bearer {token}")),
            ("Authorization: Bearer [REDACTED]".to_string(), vec![("authorization-header", 1), ("bearer-token", 1)])
        );
        // Kept: prose, a token one character short, a letter glued before the
        // word, and a scheme word with no credential after it.
        for input in [
            "the bearer of bad news".to_string(),
            format!("Bearer {}", &token[..19]),
            format!("xBearer {token}"),
            "Bearer token for the API".to_string(),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f51_12_a_value_under_a_key_name_goes_only_in_the_shape_of_a_secret() {
        // Made-up values. Removed: a value of 16 or more characters of the
        // value alphabet with a digit, the name kept.
        for (input, output) in [
            ("SIGNING_KEY=AbCdEfGh12345678Zq9x", "SIGNING_KEY=[REDACTED]"),
            ("\"webhook_key\": \"q8Zt3mVx9LpR2sYw7NbK\"", "\"webhook_key\": \"[REDACTED]\""),
            ("stripe-key: 'AbCdEfGh12345678+/=='", "stripe-key: '[REDACTED]'"),
            ("ENCRYPTION_KEY := AbCdEfGh12345678Zq9x", "ENCRYPTION_KEY := [REDACTED]"),
            ("export LICENSE-KEY=abcdefghijklmnopq9 next", "export LICENSE-KEY=[REDACTED] next"),
            ("abcdefghijklmnopq9_key=abcdefghijklmnopq9", "abcdefghijklmnopq9_key=[REDACTED]"),
            // The `:` forms copied from `secret-assignment`.
            ("x_key:AbCdEfGh12345678Zq9x", "x_key:[REDACTED]"),
            ("x_key: AbCdEfGh12345678Zq9x", "x_key: [REDACTED]"),
            // A dotted value goes whole (owner, 2026-12-04), and a full stop
            // after a bare value stays; a quoted value takes its full stops.
            ("SIGNING_KEY=AbCdEfGh12345678.Zq9xWv8uTs7rQp6o", "SIGNING_KEY=[REDACTED]"),
            ("SIGNING_KEY=AbCdEfGh12345678.", "SIGNING_KEY=[REDACTED]."),
            ("\"webhook_key\": \"q8Zt3mVx9LpR2sYw7NbK.\"", "\"webhook_key\": \"[REDACTED]\""),
            // Known false hits, pinned so a change shows.
            ("idempotency_key=2026-12-04-order-1234", "idempotency_key=[REDACTED]"),
            ("cache_key=550e8400-e29b-41d4-a716-446655440000", "cache_key=[REDACTED]"),
            ("partition_key=\"customer_region_2024\"", "partition_key=\"[REDACTED]\""),
            ("path_key=src/components/v2/Button.tsx", "path_key=[REDACTED]"),
            ("object_key=uploads/2026/a.png", "object_key=[REDACTED]"),
            ("host_key=db01.internal.example.com", "host_key=[REDACTED]"),
            ("config.cache_key=v1.2.3-build.20261204", "config.cache_key=[REDACTED]"),
            ("if cache_key==abcdefghijklmn12 {", "if cache_key=[REDACTED] {"),
            // A type with a digit after a name ending in `_KEY` (6 lines of
            // the cargo registry, 2026-12-10).
            ("pub const SIGNATURE_KEY: X509HardwareKeyUsageFlags = 1i32;", "pub const SIGNATURE_KEY: [REDACTED] = 1i32;"),
            // Partly removed, known leftovers: a bare value stops at the first
            // character outside its alphabet, and the rest is stored.
            ("x_key=AbCdEfGh12345678Zq9xWv8u:rest", "x_key=[REDACTED]:rest"),
            ("x_key=AbCdEfGh12345678Zq9xWv8u(rest)", "x_key=[REDACTED](rest)"),
            ("SIGNING_KEY=AbCdEfGh12345678@host", "SIGNING_KEY=[REDACTED]@host"),
            ("SIGNING_KEY=AbCdEfGh12345678%2Fmore", "SIGNING_KEY=[REDACTED]%2Fmore"),
            ("SIGNING_KEY=AbCdEfGh12345678.Zq9x:Wv8uTs7rQp6o", "SIGNING_KEY=[REDACTED]:Wv8uTs7rQp6o"),
        ] {
            assert_eq!(text_of(input), (output.to_string(), vec![("key-assignment", 1)]), "{input:?}");
            assert_eq!(text_of(output).0, output, "a second pass: {input:?}");
        }
        // Kept: no digit, under 16 characters (full stops at the end not
        // counted), a quoted value with another character in it, a call, no
        // `_` or `-` before `key`, and a run before another character that is
        // too short or has no digit, however long the rest.
        for input in [
            "sort_key=\"created_at\"",
            "foreign_key: \"users.id\"",
            "foreign_key: \"public.users.id\"",
            "partition_key=\"customer_id\"",
            "primary_key=True",
            "cacheKey=AbCdEfGh12345678Zq9xWv8u",
            "monkey=AbCdEfGh12345678Zq9xWv8u",
            "cache_key = make_key(u)",
            "let sort_key: String",
            "-key=server.key",
            "version_key=1.2.3",
            "public_key=id_ed25519.pub",
            "sort_key=\"users:id_2024_region_x\"",
            "sort_key=\"createdAtDescendingOrderX\"",
            "x_key=abcdefghijklmn5",
            "x_key=abcdefghijklmn5.",
            "x_key=AbCdEfGh1234567!8Zq9xWv8uTs7rQp6oLongTail",
            "x_key=Ab!CdEfGh12345678Zq9xWv8uTs7rQp6oLongTail",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
        // A key id of capitals only and its tail: no digit, so this rule
        // keeps the value; the AWS rule still takes the key id.
        let value = format!("{}{}-tail-of-the-value", "AKIA", "Q".repeat(16));
        assert_eq!(
            text_of(&format!("x_key={value}")),
            ("x_key=[REDACTED]-tail-of-the-value".to_string(), vec![("aws-access-key-id", 1)])
        );
    }

    #[test]
    fn f51_12_openai_keys_go_and_the_example_value_stays() {
        let g = Gen::new(5112);
        for prefix in ["sk-proj-", "sk-svcacct-", "sk-admin-"] {
            for body in [g.text(URLSAFE, 20), g.text(URLSAFE, 120)] {
                let input = format!("key {prefix}{body} end");
                assert_eq!(text_of(&input), ("key [REDACTED] end".to_string(), vec![("openai-key", 1)]), "{input:?}");
            }
            // One character short of the 20 the rule takes.
            let short = format!("{prefix}{}", g.text(URLSAFE, 19));
            assert_eq!(text_of(&short), (short.clone(), vec![]), "{short:?}");
        }
        // OpenAI's own example value (8 characters after the prefix), and a
        // prefix not on the list, are kept.
        for input in ["sk-admin-1234abcd".to_string(), format!("sk-None-{}", g.text(URLSAFE, 40))] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
        // Known false hits, pinned so a change shows: the rule has no left
        // edge, so a hyphenated name holding a prefix and 20 more name
        // characters loses that part.
        for (input, output) in [("helpdesk-admin-notifications-service", "helpde[REDACTED]"), ("task-proj-management-dashboard-v2", "ta[REDACTED]")] {
            assert_eq!(text_of(input), (output.to_string(), vec![("openai-key", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f51_12_a_second_pass_may_remove_more_after_a_new_rule() {
        // The class named at `REDACTED`. A capital age key glued before
        // `bearer` leaves no word boundary there, so the first pass keeps
        // the token; the second sees `]bearer` and removes it.
        let g = Gen::new(5113);
        let token = g.text(ALNUM, 24);
        let (once, _) = text_of(&format!("AGE-SECRET-KEY-1{}bearer {token}", g.text(BECH32, 58)));
        assert_eq!(once, format!("[REDACTED]bearer {token}"));
        let (twice, _) = text_of(&once);
        assert_eq!(twice, "[REDACTED]bearer [REDACTED]");
        assert_eq!(text_of(&twice).0, twice);
        // A `key-assignment` value with a `/` in it had stopped a URL's
        // password; its removal takes the `/` away, so the second pass
        // removes the password. The third pass changes nothing.
        for (input, first) in [
            ("postgres://user:pw_key=AB/CDEFGH12345678.@host", "postgres://user:pw_key=[REDACTED].@host"),
            ("postgres://user:pw_key=AB/CD.EFGH12345678@host", "postgres://user:pw_key=[REDACTED]@host"),
        ] {
            let (once, _) = text_of(input);
            assert_eq!(once, first);
            let (twice, _) = text_of(&once);
            assert_eq!(twice, "postgres://user:[REDACTED]@host");
            assert_eq!(text_of(&twice).0, twice);
        }
    }

    /// Not a test. A private key's first or last line with `label` (such as
    /// `RSA `) before the name, built here.
    fn key_line(word: &str, label: &str) -> String {
        let dashes = "-".repeat(5);
        format!("{dashes}{word} {label}{}{dashes}", ["PRIVATE", "KEY"].join(" "))
    }

    #[test]
    fn f_b8_block_marks_reads_each_mark() {
        use super::{block_marks, BlockMarks};
        let (begin, end) = (key_line("BEGIN", ""), key_line("END", "RSA "));
        let marks = |private_open, key_open, bare, begin, closing| BlockMarks { private_open, key_open, bare, begin, closing };
        for (text, want) in [
            ("deploy".to_string(), marks(false, false, false, false, false)),
            ("<private>".to_string(), marks(true, false, true, false, false)),
            ("a <private> b".to_string(), marks(true, false, false, false, false)),
            ("<private>x</private>".to_string(), marks(false, false, false, false, true)),
            ("x </private> y".to_string(), marks(false, false, false, false, true)),
            ("<private>a</private> <private> \n\t".to_string(), marks(true, false, true, false, true)),
            (begin.clone(), marks(false, true, true, true, false)),
            (format!("{begin}\nAbc123"), marks(false, true, false, true, false)),
            (format!("{begin}\nAbc123\n{end}"), marks(false, false, false, true, true)),
            (end.clone(), marks(false, false, false, false, true)),
            // Bare once the `<private>` block after the header is removed.
            (format!("{begin} <private>x"), marks(true, true, true, true, false)),
            (format!("{begin}\nAbc <private>x"), marks(true, true, false, true, false)),
            (format!("<private>{begin}"), marks(true, false, true, true, false)),
            (format!("{begin}<private>{end}</private>"), marks(false, true, true, true, true)),
            (format!("{begin}\nAbc<private>{end}</private>"), marks(false, true, false, true, true)),
            (format!("<private>{end}"), marks(true, false, false, false, true)),
            ("<PRIVATE> x".to_string(), marks(false, false, false, false, false)),
            (begin.to_lowercase(), marks(false, false, false, false, false)),
            // A removed block leaves one space, which joins a first line.
            (format!("{}BEGIN<private>x</private>{}{}\nAbc", "-".repeat(5), ["PRIVATE", "KEY"].join(" "), "-".repeat(5)), marks(false, true, false, true, true)),
            // A BEGIN line that shares its dashes with the line before it.
            (format!("{end}{begin}BEGIN {}{end}", ["PRIVATE", "KEY"].join(" ")), marks(false, true, false, true, true)),
            (format!("{begin}BEGIN {}{}", ["PRIVATE", "KEY"].join(" "), "-".repeat(5)), marks(false, true, true, true, false)),
        ] {
            assert_eq!(block_marks(&text), want, "{text:?}");
        }
        // Rules that could not be compiled read as every mark, so the caller
        // keeps only the marker.
        assert_eq!(super::block_marks_with("deploy", None), marks(true, true, true, true, true));
        assert_eq!(super::block_marks_with("deploy", None).closer(), "</private>\n-----END PRIVATE KEY-----");
    }

    #[test]
    fn f_b8_the_key_lines_are_the_pem_rule_s() {
        assert_eq!(RULES[0].id, "pem-private-key");
        assert_eq!(RULES[0].pattern, format!(r"{}(?s:.*?)(?:{}|\z)", super::KEY_BEGIN, super::KEY_END));
    }

    #[test]
    fn f_b8_block_marks_agree_with_redact_and_the_closer_ends_the_block() {
        // Property test: texts made of tags, key lines, their pieces, and
        // words. `private_open` and `key_open` are what `redact` reads; the
        // closer ends every block the text ends inside, and `redact` of the
        // text with it returns exactly what `redact` of the text returns.
        use super::{block_marks, strip_private};
        let pem = compile(&RULES[..1]).expect("compiles");
        let fragments = [
            "<private>".to_string(), "</private>".to_string(), "<private".to_string(), ">".to_string(),
            key_line("BEGIN", ""), key_line("BEGIN", "RSA "), key_line("BEGIN", "PGP "), key_line("END", ""),
            key_line("END", "EC "), "-".repeat(5), "BEGIN ".to_string(), ["PRIVATE", "KEY"].join(" "),
            " ".to_string(), "\n".to_string(), "\t".to_string(), "deploy".to_string(), "api_key=".to_string(),
            "BEGIN".to_string(), "x".to_string(),
        ];
        let ends_with_probe = |text: &str| match redact(text) {
            Redacted::Text { text, .. } => text.ends_with("\n."),
            Redacted::Withheld(reason) => panic!("{reason:?}"),
        };
        let mut open = [0; 4];
        for seed in 0..3000u64 {
            let g = Gen::new(seed + 7000);
            let text: String = (0..g.below(9)).map(|_| fragments[g.below(fragments.len())].as_str()).collect();
            let marks = block_marks(&text);
            let (stripped, _) = strip_private(&format!("{text}\n."));
            assert_eq!(marks.private_open, !stripped.ends_with("\n."), "{text:?}");
            let (stripped, _) = strip_private(&text);
            let key_open = match redact_with(&format!("{stripped}\n."), Some(&pem)) {
                Redacted::Text { text, .. } => !text.ends_with("\n."),
                Redacted::Withheld(reason) => panic!("{reason:?}"),
            };
            assert_eq!(marks.key_open, key_open, "{text:?}");
            let either = marks.private_open || marks.key_open;
            assert_eq!(ends_with_probe(&format!("{text}\n.")), !either, "{text:?}");
            assert!(ends_with_probe(&format!("{text}{}\n.", marks.closer())), "{text:?}");
            assert_eq!(redact(&format!("{text}{}", marks.closer())), redact(&text), "{text:?}");
            assert!(!marks.bare || either, "{text:?}");
            open[usize::from(marks.private_open) * 2 + usize::from(marks.key_open)] += 1;
        }
        assert!(open.iter().all(|n| *n >= 100), "{open:?}");
    }

    #[test]
    fn f_b8_a_mark_is_bare_with_no_letter_or_digit_after_it() {
        // The F-B8 attack on rule (iii): `bare` read only whitespace as
        // nothing, so ` -->`, a zero-width space, a byte order mark, or a NUL
        // after the mark left it not bare. A letter or digit in any script
        // (`char::is_alphanumeric`) is text of the block.
        use super::block_marks;
        let begin = key_line("BEGIN", "");
        for mark in ["<private>", begin.as_str()] {
            for (after, bare) in [
                (" -->", true), ("\u{200b}", true), ("\u{feff}", true), ("\u{0}", true), (" \u{a0}\r\n", true),
                ("--- ; _ .", true), ("\\n", false), (" -->x", false), (" é", false), (" \u{663}", false), ("\u{200b}7", false),
            ] {
                let marks = block_marks(&format!("deploy {mark}{after}"));
                assert_eq!(marks.bare, bare, "{mark:?} {after:?}");
                assert!(marks.private_open || marks.key_open, "{mark:?} {after:?}");
            }
        }
    }

    #[test]
    fn f_b8_block_marks_agree_with_redact_with_no_letters_after_a_mark() {
        // Property test: any text, then a tag or a BEGIN line, then only
        // characters that are not letters or digits. The text ends inside a
        // block and its mark is bare; the closer ends the block, and `redact`
        // of the text with it returns what `redact` of the text returns.
        use super::block_marks;
        let fragments = [
            "<private>".to_string(), "</private>".to_string(), key_line("BEGIN", ""), key_line("BEGIN", "RSA "),
            key_line("END", ""), "-".repeat(5), "deploy".to_string(), " ".to_string(), "\n".to_string(), "x".to_string(),
        ];
        let marks_list = ["<private>".to_string(), key_line("BEGIN", ""), key_line("BEGIN", "EC ")];
        let after = [" -->", "\u{200b}", "\u{feff}", "\u{0}", "\u{a0}", "\r", "-", ">", ";", " "];
        for seed in 0..1000u64 {
            let g = Gen::new(seed + 9000);
            let head: String = (0..g.below(6)).map(|_| fragments[g.below(fragments.len())].as_str()).collect();
            let tail: String = (0..g.below(4)).map(|_| after[g.below(after.len())]).collect();
            let text = format!("{head}{}{tail}", marks_list[g.below(marks_list.len())]);
            let marks = block_marks(&text);
            assert!(marks.bare && (marks.private_open || marks.key_open), "{text:?}");
            let probe = match redact(&format!("{text}{}\n.", marks.closer())) {
                Redacted::Text { text, .. } => text,
                Redacted::Withheld(reason) => panic!("{reason:?}"),
            };
            assert!(probe.ends_with("\n."), "{text:?}");
            assert_eq!(redact(&format!("{text}{}", marks.closer())), redact(&text), "{text:?}");
        }
    }

    /// Not a test. One fake for each F-B11a shape (bug F-B11a, the
    /// whole-project review of 2026-12-23), built at test time like `fake`:
    /// 0 curl's `-u`, 1 `mysql -p`, 2 `--password <value>`, 3 a `.netrc`
    /// entry, 4 SQL `PASSWORD '…'`, 5 SQL `IDENTIFIED BY '…'`, 6 a `_PASS=`
    /// shell name, 7 `MYSQL_PWD=`. In each, the words its rule needs follow
    /// a space, a `$` or a line break, so the glued letter of `contexts`
    /// stays outside them. Returns the text to plant, the part that must not
    /// survive, and the rule that counts it.
    fn fake_f_b11a(shape: usize, g: &Gen) -> (String, String, &'static str) {
        const REST: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#%&*+-./:;=?@^_|~,$";
        let pick = |g: &Gen, items: &[&str]| items[g.below(items.len())].to_string();
        let secret = format!("{}{}", g.text(ALNUM, 1), g.text(REST, 11 + g.below(30)));
        let quoted = |g: &Gen| match g.below(3) {
            0 => secret.clone(),
            1 => format!("'{secret}'"),
            _ => format!("\"{secret}\""),
        };
        let text = match shape {
            0 => {
                let opt = pick(g, &["-u ", "-u", "--user ", "--user=", "-U ", "--proxy-user "]);
                let user = format!("u{}", g.text(LOWER_HEX, 5));
                let cred = match g.below(3) {
                    0 => format!("{user}:{secret}"),
                    1 => format!("'{user}:{secret}'"),
                    _ => format!("\"{user}:{secret}\""),
                };
                match g.below(3) {
                    0 => format!("$ curl -s {opt}{cred} https://api.example.test/v1"),
                    1 => format!("$ curl https://api.example.test/v1 -X POST {opt}{cred}"),
                    _ => format!("$ curl -s \\\n  {opt}{cred} \\\n  https://api.example.test/v1"),
                }
            }
            1 => {
                let prog = pick(g, &["mysql", "mysqldump", "mysqladmin", "mariadb", "mariadb-dump"]);
                let pw = quoted(g);
                match g.below(3) {
                    0 => format!("$ {prog} -u root -p{pw} app_db"),
                    1 => format!("$ sudo {prog} -h 127.0.0.1 -P 3306 -p{pw} -e 'select 1'"),
                    _ => format!("$ {prog} -u root \\\n  -p{pw} app_db"),
                }
            }
            2 => {
                let flag = pick(g, &["--password", "--db-password", "--passwd", "--admin-password"]);
                let pw = quoted(g);
                match g.below(2) {
                    0 => format!("$ docker login -u someone {flag} {pw} registry.example.test"),
                    _ => format!("$ tool connect {flag}\t {pw}"),
                }
            }
            3 => {
                let host = format!("h{}.example.test", g.text(LOWER_HEX, 4));
                let pw = if g.below(2) == 0 { secret.clone() } else { format!("\"{secret}\"") };
                let entry = match g.below(4) {
                    0 => format!("machine {host} login someone password {pw}"),
                    1 => format!("machine {host}\nlogin someone\npassword {pw}"),
                    2 => format!("machine {host}\n\tlogin someone\n\taccount acct\n\tpassword {pw}\n"),
                    _ => format!("default login anonymous password {pw}"),
                };
                format!("$ cat .netrc\n{entry}")
            }
            4 => match g.below(3) {
                0 => format!("CREATE USER app WITH PASSWORD '{secret}';"),
                1 => format!("alter role app with login encrypted password '{secret}' valid until 'infinity';"),
                _ => format!("psql -c \"CREATE ROLE app LOGIN PASSWORD '{secret}'\""),
            },
            5 => match g.below(4) {
                0 => format!("CREATE USER 'app'@'%' IDENTIFIED BY '{secret}';"),
                1 => format!("create user 'app'@'localhost'\n  identified with caching_sha2_password by '{secret}'\n  password expire;"),
                2 => format!("ALTER USER app IDENTIFIED BY \"{secret}\";"),
                _ => format!("mysql -e \"CREATE USER 'app'@'%' IDENTIFIED BY '{secret}'\""),
            },
            6 => {
                let name = pick(g, &["DB_PASS", "SMTP_PASS", "RABBITMQ_DEFAULT_PASS", "REDIS_PASS"]);
                let pw = quoted(g);
                match g.below(3) {
                    0 => format!("export {name}={pw}"),
                    1 => format!("$ {name}={pw} ./run.sh"),
                    _ => format!("docker run -e {name}={pw} app"),
                }
            }
            _ => {
                let pw = quoted(g);
                match g.below(3) {
                    0 => format!("export MYSQL_PWD={pw}"),
                    1 => format!("$ MYSQL_PWD={pw} mysql -u root app"),
                    _ => format!("env MYSQL_PWD={pw} mysqldump app > a.sql"),
                }
            }
        };
        let rule = match shape {
            0 => "curl-user-password",
            1 => "mysql-password",
            3 => "netrc-password",
            _ => "secret-assignment",
        };
        (text, secret, rule)
    }

    /// Not a test. Property test for one F-B11a shape, as
    /// `f51_3d_the_added_forms_do_not_survive_in_any_context`: 40 fakes in
    /// the 8 contexts; no 8 characters in a row of the value survive, and
    /// alone the shape's rule counts it. Then each exact case (the words
    /// before the value stay; pinned costs and leftovers too) and its second
    /// pass. Then each near miss and stated miss: byte for byte, no count.
    fn check_f_b11a_shape(shape: usize, exact: &[(String, String)], near: &[String]) {
        for seed in 0..40u64 {
            let g = Gen::new(seed * 1000 + 11 + shape as u64);
            let (planted, secret, rule) = fake_f_b11a(shape, &g);
            for input in contexts(&planted) {
                let (out, counts) = text_of(&input);
                assert!(leaks(&out, &secret).is_none(), "shape {shape} seed {seed}: {input:?} -> {out:?}");
                assert!(!counts.is_empty(), "shape {shape} seed {seed}: {input:?}");
            }
            let (_, counts) = text_of(&planted);
            assert!(counts.iter().any(|(id, n)| *id == rule && *n >= 1), "shape {shape} seed {seed}: {planted:?} {counts:?}");
        }
        for (input, output) in exact {
            assert_eq!(&text_of(input).0, output, "shape {shape}: {input:?}");
            assert_eq!(&text_of(output).0, output, "shape {shape}, a second pass: {input:?}");
        }
        for input in near {
            assert_eq!(text_of(input), (input.clone(), vec![]), "shape {shape}: {input:?}");
        }
    }

    /// Not a test. A made-up value of 16 letters and digits.
    fn made_up(seed: u64) -> String {
        Gen::new(seed).text(ALNUM, 16)
    }

    /// Not a test. Each `(input, output)` pair as owned strings.
    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    /// Not a test. Each string as an owned string.
    fn owned(list: &[&str]) -> Vec<String> {
        list.iter().map(|text| text.to_string()).collect()
    }

    #[test]
    fn f_b11a_a_curl_user_password_goes_and_the_user_stays() {
        let v = made_up(110);
        let mut exact = vec![
            (format!("curl -u admin:{v} https://x.test"), "curl -u admin:[REDACTED] https://x.test".to_string()),
            (format!("curl --user 'admin:{v} x' https://x.test"), "curl --user 'admin:[REDACTED]' https://x.test".to_string()),
            (format!("curl -s \\\n  --proxy-user \"me@x.test:{v}\" -x proxy https://x.test"), "curl -s \\\n  --proxy-user \"me@x.test:[REDACTED]\" -x proxy https://x.test".to_string()),
            (format!("curl https://x.test -uadmin:{v}"), "curl https://x.test -uadmin:[REDACTED]".to_string()),
            // A URL's password between `curl` and `-u` goes too: the reason
            // this is a rule of its own.
            (format!("curl https://a:{v}y@x.test -u admin:{v}"), "curl https://a:[REDACTED]@x.test -u admin:[REDACTED]".to_string()),
        ];
        // Cost, pinned: a `-u` with a colon after `curl` on the same line.
        exact.extend(pairs(&[("curl -s x.test | docker run -u 1000:1000 app", "curl -s x.test | docker run -u 1000:[REDACTED] app")]));
        let mut near = owned(&[
            "docker run -u 1000:1000 app",
            "git push -u origin main",
            "curl -u admin https://x.test",
            "curl -u admin:<password> https://x.test",
            "curl -u admin:$PASS https://x.test",
            "curl --user-agent \"a:b\" https://x.test",
        ]);
        // Stated misses: `-u` in a bundle, and an argument list.
        near.extend([format!("curl -su admin:{v} https://x.test"), format!("[\"curl\", \"-u\", \"admin:{v}\"]")]);
        check_f_b11a_shape(0, &exact, &near);
        // Leftover, pinned: a second `-u` in the same command keeps its
        // value, and a second pass, reading on past the first, removes it.
        let once = format!("curl -u a:[REDACTED] -u b:{v}x https://x.test");
        assert_eq!(text_of(&format!("curl -u a:{v} -u b:{v}x https://x.test")).0, once);
        assert_eq!(text_of(&once).0, "curl -u a:[REDACTED] -u b:[REDACTED] https://x.test");
    }

    #[test]
    fn f_b11a_a_mysql_dash_p_password_goes_and_the_command_stays() {
        let v = made_up(111);
        let exact = vec![
            (format!("mysql -u root -p{v} app"), "mysql -u root -p[REDACTED] app".to_string()),
            (format!("mysqldump -u root -p'{v} x' app > a.sql"), "mysqldump -u root -p'[REDACTED]' app > a.sql".to_string()),
            (format!("mariadb -u root \\\n  -p\"{v}\" app"), "mariadb -u root \\\n  -p\"[REDACTED]\" app".to_string()),
            // A `secret-assignment` value between the program and `-p` goes
            // too: the reason this is a rule of its own.
            (format!("mysql -e \"CREATE USER 'a'@'%' IDENTIFIED BY '{v}'\" -u root -p{v}x"), "mysql -e \"CREATE USER 'a'@'%' IDENTIFIED BY '[REDACTED]'\" -u root -p[REDACTED]".to_string()),
            // A glued `-p` of another command on the same line: a cost until
            // the attack round, which ends the search at `;`, `&` or `|`.
            ("mysql app; ssh -p2222 host".to_string(), "mysql app; ssh -p2222 host".to_string()),
        ];
        let near = owned(&[
            "mysql -u root -p app_db",
            "mysql -h db -P3306 app_db",
            "ssh -p 22 host",
            "ssh -p2222 host && mkdir -p /tmp/x",
            "mysql -u root -p$DB_PASS app_db",
            "mysql -u root -p<password> app_db",
            "mysql_config --cflags -pthread",
            "the `mysql -p` form",
        ]);
        check_f_b11a_shape(1, &exact, &near);
        // Leftover, pinned: a second `-p` in the same command keeps its
        // value, and a second pass removes it.
        let once = format!("mysql -p[REDACTED] -p{v}x app");
        assert_eq!(text_of(&format!("mysql -p{v} -p{v}x app")).0, once);
        assert_eq!(text_of(&once).0, "mysql -p[REDACTED] -p[REDACTED] app");
    }

    #[test]
    fn f_b11a_a_password_after_a_space_goes_and_the_flag_stays() {
        let v = made_up(112);
        let mut exact = vec![
            (format!("docker login -u me --password {v} registry.test"), "docker login -u me --password [REDACTED] registry.test".to_string()),
            (format!("tool --db-password '{v} x' --host db"), "tool --db-password '[REDACTED]' --host db".to_string()),
            (format!("tool --PASSWD \"{v}\""), "tool --PASSWD \"[REDACTED]\"".to_string()),
        ];
        // Costs, pinned: a help line's placeholder word, and MySQL's
        // `--password dbname`.
        exact.extend(pairs(&[
            ("  -p, --password string   Password", "  -p, --password [REDACTED]   Password"),
            ("mysql --password app_db", "mysql --password [REDACTED]"),
        ]));
        let near = owned(&[
            "docker login --password-stdin registry.test",
            "docker login --password - registry.test",
            "tool --password <value>",
            "tool --password $PASSWORD --host db",
            "tool --password --host db",
            "tool --password\n",
            "a two-word--password field",
        ]);
        check_f_b11a_shape(2, &exact, &near);
    }

    #[test]
    fn f_b11a_a_netrc_password_goes_and_the_machine_and_login_stay() {
        let v = made_up(113);
        let exact = vec![
            (format!("machine x.test login me password {v}"), "machine x.test login me password [REDACTED]".to_string()),
            (format!("machine x.test\n  login me\n  password \"{v} x\"\n"), "machine x.test\n  login me\n  password \"[REDACTED]\"\n".to_string()),
            (format!("default login anonymous password {v}"), "default login anonymous password [REDACTED]".to_string()),
            // A token that is itself a secret-named assignment goes too: the
            // reason this is a rule of its own.
            (format!("machine x.test login api_key={v} password {v}x"), "machine x.test login api_key=[REDACTED] password [REDACTED]".to_string()),
        ];
        let near = owned(&[
            "the default password is admin",
            "a machine password is rotated every 30 days",
            "machine x.test login me",
            "Machine x.test login me password later",
        ]);
        check_f_b11a_shape(3, &exact, &near);
    }

    #[test]
    fn f_b11a_an_sql_password_literal_goes_and_the_statement_stays() {
        let v = made_up(114);
        let exact = vec![
            (format!("CREATE USER app WITH PASSWORD '{v}';"), "CREATE USER app WITH PASSWORD '[REDACTED]';".to_string()),
            (format!("alter role app encrypted password '{v} x' valid until 'infinity';"), "alter role app encrypted password '[REDACTED]' valid until 'infinity';".to_string()),
        ];
        let mut near = owned(&["the password is in the vault", "ALTER ROLE app PASSWORD NULL;", "CREATE USER app PASSWORD EXPIRE;", "print('bad password ' + name)"]);
        // Stated miss: MySQL's `SET PASSWORD FOR`.
        near.push(format!("SET PASSWORD FOR 'app'@'%' = '{v}';"));
        check_f_b11a_shape(4, &exact, &near);
    }

    #[test]
    fn f_b11a_an_identified_by_literal_goes_and_the_statement_stays() {
        let v = made_up(115);
        let mut exact = vec![
            (format!("CREATE USER 'app'@'%' IDENTIFIED BY '{v}';"), "CREATE USER 'app'@'%' IDENTIFIED BY '[REDACTED]';".to_string()),
            (format!("alter user app\n  identified with caching_sha2_password\n  by \"{v} x\";"), "alter user app\n  identified with caching_sha2_password\n  by \"[REDACTED]\";".to_string()),
        ];
        // Cost, pinned: prose quoting a word after "identified by".
        exact.extend(pairs(&[("the program identified by 'sequence' and", "the program identified by '[REDACTED]' and")]));
        let mut near = owned(&[
            "the user identified by the id",
            "CREATE USER 'app'@'%' IDENTIFIED BY RANDOM PASSWORD;",
            "CREATE USER 'app'@'%' IDENTIFIED WITH auth_socket;",
            "a row identified by ' its key'",
        ]);
        // Stated miss: Oracle's unquoted password.
        near.push(format!("CREATE USER app IDENTIFIED BY {v};"));
        check_f_b11a_shape(5, &exact, &near);
    }

    #[test]
    fn f_b11a_a_pass_shell_name_s_value_goes_and_the_name_stays() {
        let v = made_up(116);
        let exact = vec![
            (format!("export DB_PASS={v}"), "export DB_PASS=[REDACTED]".to_string()),
            (format!("RABBITMQ_DEFAULT_PASS='{v} x' ./run.sh"), "RABBITMQ_DEFAULT_PASS='[REDACTED]' ./run.sh".to_string()),
        ];
        let mut near = owned(&[
            "bypass=1 compass=north",
            "pub const FIRST_PASS: u32 = 1;",
            "FIRST_PASS = 1",
            "DB_PASS_FILE=/run/secrets/db",
            "DB_PASS=$SECRET",
            "if [ $DB_PASS == x ]; then",
            "cat $DB_PASS",
        ]);
        // Stated misses: another letter case, `: `, and `pass` as the whole name.
        near.extend([format!("export db_pass={v}"), format!("DB_PASS: {v}"), format!("pass={v}")]);
        check_f_b11a_shape(6, &exact, &near);
    }

    #[test]
    fn f_b11a_a_mysql_pwd_value_goes_and_the_working_folder_stays() {
        let v = made_up(117);
        let exact = vec![
            (format!("export MYSQL_PWD={v}"), "export MYSQL_PWD=[REDACTED]".to_string()),
            (format!("MYSQL_PWD=\"{v} x\" mysql -u root"), "MYSQL_PWD=\"[REDACTED]\" mysql -u root".to_string()),
        ];
        let mut near = owned(&["PWD=/some/dir", "OLDPWD=/some/dir", "cd $PWD", "MYSQL_PWD_FILE=/run/secrets/db", "export PWD=/some/dir"]);
        // Stated miss: a `_PWD` name other than MySQL's.
        near.push(format!("DB_PWD={v}"));
        check_f_b11a_shape(7, &exact, &near);
    }

    #[test]
    fn f_b11a_the_f_b14_near_misses_are_redacted_as_before() {
        // Must not (F-B11): no more redaction than at `4f545e6` on F-B14's
        // near misses. Each output here is what `main` returns.
        for (input, output, counts) in [
            ("task_test_RunnerHarness", "ta[REDACTED]", vec![("stripe-key", 1)]),
            ("token:refresh_success", "token:[REDACTED]", vec![("secret-assignment", 1)]),
            ("password: string;", "password: [REDACTED];", vec![("secret-assignment", 1)]),
        ] {
            assert_eq!(text_of(input), (output.to_string(), counts), "{input:?}");
        }
    }

    #[test]
    fn f_b11a_starting_at_the_secret_finds_what_starting_before_it_finds() {
        // The property `redact`'s search loop relies on (F-51.3b, PR #246
        // review N1), for the rules and branches F-B11a adds: a match that starts
        // before a secret finds the same secret or none. As in the locked
        // test `f51_3b_starting_at_the_secret_finds_what_starting_before_it_finds`,
        // the loop is run without that term, here reading every named group,
        // on glued layouts of the new shapes.
        fn without_the_term(text: &str, rules: &[(&'static str, regex::Regex)]) -> (String, Vec<(&'static str, usize)>) {
            let (mut counts, mut spans) = (Vec::new(), Vec::new());
            for (id, regex) in rules {
                let (mut found, mut at, mut reach, mut counted_to) = (0, 0, 0, 0);
                while let Some(caps) = regex.captures_at(text, at) {
                    let whole = caps.get(0).expect("group 0 is the match");
                    let secret = regex.capture_names().flatten().find_map(|name| caps.name(name)).unwrap_or(whole);
                    spans.push((secret.start(), secret.end()));
                    if secret.end() > counted_to {
                        found += 1;
                        counted_to = secret.end();
                    }
                    reach = reach.max(whole.end());
                    at = (whole.start() + 1).max(reach.saturating_sub(super::RESCAN_BYTES));
                }
                if found > 0 {
                    counts.push((*id, found));
                }
            }
            spans.sort_unstable();
            let (mut out, mut kept_to) = (String::new(), 0);
            let mut open: Option<(usize, usize)> = None;
            for (start, end) in spans {
                match open {
                    Some((from, to)) if start <= to => open = Some((from, to.max(end))),
                    _ => {
                        if let Some((from, to)) = open {
                            out.push_str(&text[kept_to..from]);
                            out.push_str(REDACTED);
                            kept_to = to;
                        }
                        open = Some((start, end));
                    }
                }
            }
            if let Some((from, to)) = open {
                out.push_str(&text[kept_to..from]);
                out.push_str(REDACTED);
                kept_to = to;
            }
            out.push_str(&text[kept_to..]);
            (out, counts)
        }
        let rules = compile(RULES).expect("the rules compile");
        let glue = ["", "", " ", "\t", "\n", "x", "_", ":", "=", "'", "\"", "-", "é", "\\\n", "$ ", "curl -u a:", "mysql -p"];
        let mut changed = 0;
        for seed in 0..3000u64 {
            let g = Gen::new(seed + 11_000);
            let mut input = String::new();
            for _ in 0..2 + g.below(4) {
                input.push_str(glue[g.below(glue.len())]);
                let (planted, _, _) = fake_f_b11a(g.below(8), &g);
                input.push_str(&planted);
            }
            let (text, counts) = text_of(&input);
            if text != input {
                changed += 1;
            }
            assert_eq!((text, counts), without_the_term(&input, &rules), "seed {seed}: {input:?}");
        }
        // Most inputs hold a new shape's value; with any one shape's rule or
        // branch taken out, still more than 2,900 do (the break tests).
        assert!(changed >= 2900, "{changed}");
    }

    #[test]
    fn f_b11a_long_runs_of_the_new_words_are_searched_in_bounded_time() {
        // The new rules and branches scan a line from `curl`, `mysql`,
        // `machine`, `default` or `identified` on; 256 KiB runs of those
        // words with no value must not cost a search per word to the end of
        // the run.
        for unit in ["curl -u x ", "mysql -p ", "machine h login u ", "default login u ", "identified with x ", "A_PASS ", "--password\n", "password ' "] {
            let input = unit.repeat(256 * 1024 / unit.len());
            let started = std::time::Instant::now();
            let _ = text_of(&input);
            assert!(started.elapsed() < std::time::Duration::from_secs(5), "{unit:?}: {:?}", started.elapsed());
        }
    }

    #[test]
    fn f_b11a_no_rule_but_bearer_token_holds_a_unicode_word_boundary() {
        // F-B11a attack round (SPEED): a Unicode `\b` makes the `regex`
        // crate's lazy DFA give up at the first non-ASCII byte, so a rule
        // that holds one scans such text in a slower engine, several times
        // slower on CJK text. Every rule but `bearer-token` (as on `main`,
        // where its literal word keeps the scan short) uses the ASCII form
        // `(?-u:\b)`.
        for rule in RULES.iter().filter(|rule| rule.id != "bearer-token") {
            let rest = rule.pattern.replace(r"(?-u:\b)", "");
            assert!(!rest.contains(r"\b") && !rest.contains(r"\B"), "{}", rule.id);
        }
    }

    #[test]
    fn f_b11a_mysql_counts_only_as_the_program_of_a_command() {
        // Attack round R1: `mysql…` or `mariadb…` as an argument, a path, a
        // service or a package is not the program, and a `-p` after `;`,
        // `&` or `|` belongs to another command. All of these stayed on
        // `main`.
        for near in [
            "docker run -d --name mysql -p3306:3306 mysql:8",
            "docker run -v /var/lib/mysql:/data -p8080:80 nginx",
            "gcc -I/usr/include/mysql main.c -pthread -o app",
            "systemctl restart mysql && mkdir -pv /var/log/app",
            "pgrep mysqld; ps -p1234 -o pid,cmd",
            "Install mariadb-server; then run python app.py -p8000",
            "mysql app; ssh -p2222 host",
            "mysql -u root app | grep -p1",
        ] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
        // The program at a command's start: a line, `$ `, `;`, `&&`, `|`,
        // `$(`, a backtick, `sudo`, `env`, `exec`, `docker exec`, variable
        // settings, or a path ending in the name.
        let v = made_up(119);
        for (input, output) in [
            (format!("sudo mysql -u root -p{v} app"), "sudo mysql -u root -p[REDACTED] app".to_string()),
            (format!("cd /srv && mysql -u root -p{v} app"), "cd /srv && mysql -u root -p[REDACTED] app".to_string()),
            (format!("echo 'select 1' | mariadb -p{v} app"), "echo 'select 1' | mariadb -p[REDACTED] app".to_string()),
            (format!("/usr/local/bin/mysqldump -p'{v}' app"), "/usr/local/bin/mysqldump -p'[REDACTED]' app".to_string()),
            (format!("out=$(mysqldump -p{v} app)"), "out=$(mysqldump -p[REDACTED] app)".to_string()),
            (format!("env -i HOST=db mysql -p{v} app"), "env -i HOST=db mysql -p[REDACTED] app".to_string()),
            (format!("x; MYSQL_HOST=db exec mysql -h db -p{v}"), "x; MYSQL_HOST=db exec mysql -h db -p[REDACTED]".to_string()),
            (format!("run `mysql -e 'select 1; select 2' -p{v} app`"), "run `mysql -e 'select 1; select 2' -p[REDACTED] app`".to_string()),
        ] {
            assert_eq!(text_of(&input), (output, vec![("mysql-password", 1)]), "{input:?}");
        }
        let input = format!("docker exec -it db mysql -uroot -p\"{v}\"");
        assert_eq!(text_of(&input), ("docker exec -it db mysql -uroot -p\"[REDACTED]\"".to_string(), vec![("wrapped-mysql-password", 1)]));
    }

    #[test]
    fn f_b11a_a_no_password_switch_is_not_a_password_flag() {
        // Attack round R2: PostgreSQL's `-w, --no-password` takes no value.
        for near in ["pg_dump --no-password appdb > backup.sql", "psql -w --no-password appdb", "app --no-db-password now"] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
        let v = made_up(120);
        assert_eq!(text_of(&format!("app --new-password {v}")).0, "app --new-password [REDACTED]");
        assert_eq!(text_of(&format!("app --node-password {v}")).0, "app --node-password [REDACTED]");
    }

    #[test]
    fn f_b11a_netrc_words_count_only_at_a_line_start_or_after_a_quote() {
        // Attack round R3: prose that says "machine … password" is not a
        // `.netrc` entry.
        for near in ["My machine login password expired yesterday, so I reset it.", "Each build machine root password must rotate monthly."] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
        let v = made_up(121);
        for (input, output) in [
            (format!("  machine h.test login u password {v}"), "  machine h.test login u password [REDACTED]".to_string()),
            (format!("{{\"netrc\": \"machine h.test login u password {v}\"}}"), "{\"netrc\": \"machine h.test login u password [REDACTED]\"}".to_string()),
            (format!("f.write('default login u password {v}')"), "f.write('default login u password [REDACTED]')".to_string()),
        ] {
            assert_eq!(text_of(&input), (output, vec![("netrc-password", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11a_a_quoted_curl_password_alone_goes() {
        // Attack round L1: the password alone in quotes, or the user and
        // the password quoted apart.
        let v = made_up(122);
        for (input, output) in [
            (format!("curl -u admin:'{v}!x' https://x.test"), "curl -u admin:'[REDACTED]' https://x.test"),
            (format!("curl -u admin:\"{v} x\" https://x.test"), "curl -u admin:\"[REDACTED]\" https://x.test"),
            (format!("curl -u 'admin':'{v}' https://x.test"), "curl -u 'admin':'[REDACTED]' https://x.test"),
            (format!("curl --user \"admin\":{v} https://x.test"), "curl --user \"admin\":[REDACTED] https://x.test"),
        ] {
            assert_eq!(text_of(&input), (output.to_string(), vec![("curl-user-password", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11a_a_netrc_password_may_start_with_a_symbol() {
        // Attack round L5: a `.netrc` value is any run of characters (curl's
        // netrc page), so it may start with a symbol. `$` and a name in
        // capitals, or `${`, is taken for a shell variable a script writes
        // into the file, and stays.
        let v = made_up(123);
        for start in ["$q", "$Zq", "$1", "-", "{", "[", "<", "\\", "`", "="] {
            let input = format!("machine api.x.test login someone password {start}{v}");
            assert_eq!(text_of(&input).0, "machine api.x.test login someone password [REDACTED]", "{start:?}");
        }
        for near in ["machine api.x.test login someone password $TOKEN", "machine api.x.test login someone password ${GH_TOKEN}"] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
    }

    #[test]
    fn f_b11a_docker_login_dash_p_goes() {
        // Attack round L7: Docker's short form of `--password` (docker
        // login reference: "-p, --password").
        let v = made_up(124);
        for (input, output) in [
            (format!("docker login -u someone -p {v} registry.example.test"), "docker login -u someone -p [REDACTED] registry.example.test"),
            (format!("docker login registry.example.test --username someone -p '{v} x'"), "docker login registry.example.test --username someone -p '[REDACTED]'"),
        ] {
            assert_eq!(text_of(&input), (output.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
        for near in [
            "docker login -u someone --password-stdin registry.example.test",
            "docker login -u someone -p - registry.example.test",
            "docker login -u someone -p $TOKEN registry.example.test",
            "docker run -p 8080:80 app",
        ] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
    }

    #[test]
    fn f_b11a_a_netrc_entry_s_marker_is_not_matched_again() {
        // A bare `.netrc` value may start with `[`, but not `[R`, so a
        // redacted entry matches nothing on a second pass.
        for done in ["machine h.test login u password [REDACTED]", "$ cat .netrc\ndefault login u password [REDACTED]\n"] {
            assert_eq!(text_of(done), (done.to_string(), vec![]), "{done:?}");
        }
    }

    #[test]
    fn f_b11a_docker_login_s_dash_p_hides_no_password_flag_before_it() {
        // Between `docker login` and `-p` only a user name flag or a
        // registry may stand, so a `--passwd` value there is its own match
        // and is not skipped (F-51.3b).
        let v = made_up(125);
        let input = format!("docker login --passwd {v} -p {v}x registry.example.test");
        assert!(!text_of(&input).0.contains(&format!("{v} ")), "{input:?}");
    }

    #[test]
    fn f_b11a_mysql_after_a_trace_or_prompt_mark_goes() {
        // The replay of the attack round's cases found `set -x` output in a
        // tool's stderr (`+ mysql -uroot -p…`) stored after the R1 fix: a
        // shell's trace mark and its prompts (`$`, `%`, `#`, `>`) start a
        // command too.
        let v = made_up(126);
        for (input, output) in [
            (format!("mysql: [Warning] Using a password on the command line interface can be insecure.\n+ mysql -uroot -p{v} app"), "mysql: [Warning] Using a password on the command line interface can be insecure.\n+ mysql -uroot -p[REDACTED] app".to_string()),
            (format!("++ mysqldump -p{v} app"), "++ mysqldump -p[REDACTED] app".to_string()),
            (format!("% mariadb -p{v} app"), "% mariadb -p[REDACTED] app".to_string()),
            (format!("# mysql -u root -p{v}"), "# mysql -u root -p[REDACTED]".to_string()),
            (format!("> mysql -u root -p{v}"), "> mysql -u root -p[REDACTED]".to_string()),
        ] {
            assert_eq!(text_of(&input), (output, vec![("mysql-password", 1)]), "{input:?}");
        }
    }

    /// Not a test. One fake for each F-B11b shape (bug F-B11b, the
    /// whole-project review of 2026-12-23 and F-B11a's attack round, L6),
    /// built at test time like `fake`: 0 escaped JSON, 1 PHP `=>`, 2 Ruby
    /// `=>`, 3 an XML element, 4 a .NET `<add key=… value=…/>`, 5 a camel-case
    /// `…Key` name before `:`, 6 one before `=`, 7 Laravel's
    /// `APP_KEY=base64:…`, 8 a Python requests `auth` pair, 9 a YAML block
    /// scalar, 10 F-B11a's shapes with backslash-escaped quotes. The words
    /// each branch needs follow a space, a brace, a quote or a line break,
    /// so the glued letter of `contexts` stays outside them, and a YAML
    /// header is never the text's first line, as `contexts` indents only
    /// that one. Returns the text to plant, the part that must not survive,
    /// and the rule that counts it.
    fn fake_f_b11b(shape: usize, g: &Gen) -> (String, String, &'static str) {
        const REST: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#%&*+-./:;=?@^_|~,";
        let pick = |g: &Gen, items: &[&str]| items[g.below(items.len())].to_string();
        let value = format!("{}{}", g.text(ALNUM, 1), g.text(REST, 11 + g.below(30)));
        // A value of the shape `key-assignment` takes: 16 or more
        // characters, one of them a digit, and no full stop.
        let mut key = g.text("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-+/=", 15 + g.below(30));
        key.insert(g.below(key.len() + 1), char::from(b'0' + g.below(10) as u8));
        match shape {
            0 => {
                let name = pick(g, &["password", "api_key", "client_secret", "DB_PASSWORD", "access_token"]);
                let sep = pick(g, &[":", ": ", " : "]);
                (format!("{{\\\"user\\\":\\\"u1\\\",\\\"{name}\\\"{sep}\\\"{value}\\\"}}"), value, "secret-assignment")
            }
            1 => {
                let name = pick(g, &["password", "db_password", "api_key", "secret", "auth_token"]);
                let q = pick(g, &["'", "\""]);
                let text = match g.below(3) {
                    0 => format!("return [{q}{name}{q} => {q}{value}{q}];"),
                    1 => format!("$config = array({q}{name}{q}=>{q}{value}{q}, 'debug' => false);"),
                    _ => format!("  {q}{name}{q}  =>  {q}{value}{q},"),
                };
                (text, value, "secret-assignment")
            }
            2 => {
                let name = pick(g, &["password", "api_key", "secret_key_base", "access_token"]);
                let text = match g.below(3) {
                    0 => format!("{{ :{name} => \"{value}\" }}"),
                    1 => format!("conn = Faraday.new(url, :{name}=>'{value}')"),
                    _ => format!("opts = {{ \"{name}\" => \"{value}\", :ssl => true }}"),
                };
                (text, value, "secret-assignment")
            }
            3 => {
                let name = pick(g, &["password", "Password", "db.password", "client_secret", "apiKey"]);
                let text = match g.below(3) {
                    0 => format!("<{name}>{value}</{name}>"),
                    1 => format!("<server>\n  <ns:{name}>\n    {value}\n  </ns:{name}>\n</server>"),
                    _ => format!("<settings><user>u1</user><{name}> {value} </{name}></settings>"),
                };
                (text, value, "secret-assignment")
            }
            4 => {
                let name = pick(g, &["DbPassword", "Smtp.Password", "ApiKey", "ClientSecret", "AUTH_TOKEN"]);
                let text = match g.below(2) {
                    0 => format!("<appSettings>\n  <add key=\"{name}\" value=\"{value}\" />\n</appSettings>"),
                    _ => format!("<add key='{name}' value='{value}'/>"),
                };
                (text, value, "secret-assignment")
            }
            5 => {
                let name = pick(g, &["authKey", "hmacKey", "masterKey", "accountKey", "webhookSigningKey", "subscriptionKey"]);
                let text = match g.below(3) {
                    0 => format!("{{\"{name}\": \"{key}\"}}"),
                    1 => format!("  \"{name}\":\"{key}\","),
                    _ => format!("{{{name}: '{key}'}}"),
                };
                (text, key, "key-assignment")
            }
            6 => {
                let name = pick(g, &["signingKey", "encryptionKey", "sharedKey", "serverKey", "licenseKey"]);
                let text = match g.below(3) {
                    0 => format!("const {name} = \"{key}\";"),
                    1 => format!("export {name}={key}"),
                    _ => format!("config.{name} := '{key}'"),
                };
                (text, key, "key-assignment")
            }
            7 => {
                let b64 = format!("{}=", g.text(BASE64, 43));
                let text = match g.below(3) {
                    0 => format!("APP_KEY=base64:{b64}"),
                    1 => format!("APP_KEY=\"base64:{b64}\""),
                    _ => format!("export APP_KEY='base64:{b64}'"),
                };
                (text, b64, "key-assignment")
            }
            8 => {
                let user = pick(g, &["\"user\"", "'admin'", "USERNAME", "\"\"", "self.user"]);
                let q = pick(g, &["\"", "'"]);
                let text = match g.below(4) {
                    0 => format!("r = requests.get(url, auth=({user}, {q}{value}{q}))"),
                    1 => format!("session.auth = ({user},{q}{value}{q})"),
                    2 => format!("requests.post(url, auth=HTTPBasicAuth({user}, {q}{value}{q}))"),
                    _ => format!("r = requests.get(\n    url,\n    auth=(\n        {user},\n        {q}{value}{q},\n    ),\n)"),
                };
                (text, value, "python-auth-password")
            }
            9 => {
                let name = pick(g, &["password", "db_password", "client_secret", "\"api_key\"", "privateKey"]);
                let header = pick(g, &["|", "|-", "|+", ">", ">-", "|2", ">+2", "!!str |", "&pw >-"]);
                let more = g.text(ALNUM, 12);
                // The part that must not survive is the block's two lines
                // without their indent, which stays.
                let text = match g.below(3) {
                    0 => format!("creds:\n  {name}: {header}\n    {value}\n    {more}\n  user: app\n"),
                    1 => format!("---\n{name}: {header}   # set by ops\n  {value}\n\n  {more}\nnext: 1"),
                    _ => format!("items:\n  - {name}: {header}\n      {value}\n      {more}\n  - other"),
                };
                (text, format!("{value}\n{more}"), "yaml-secret-block")
            }
            _ => {
                let (text, rule) = match g.below(6) {
                    0 => (format!("$ mysql -u root -p\\\"{value}\\\" app"), "mysql-password"),
                    1 => (format!("{{\"command\": \"mysqldump -h db -u root -p\\\"{value}\\\" app\"}}"), "mysql-password"),
                    2 => (format!("{{\"cmd\": \"curl -s -u \\\"admin:{value}\\\" https://x.test\"}}"), "curl-user-password"),
                    3 => (format!("{{\"sql\": \"CREATE USER 'a'@'%' IDENTIFIED BY \\\"{value}\\\"\"}}"), "secret-assignment"),
                    4 => (format!("{{\"netrc\": \"machine h.test login u password \\\"{value}\\\"\"}}"), "netrc-password"),
                    _ => (format!("{{\"run\": \"tool --password \\\"{value}\\\" --host db\"}}"), "secret-assignment"),
                };
                (text, value, rule)
            }
        }
    }

    /// Not a test. Property test for one F-B11b shape, as
    /// `check_f_b11a_shape`: 40 fakes in the 8 contexts; no 8 characters in a
    /// row of the value survive, and alone the shape's rule counts it. Then
    /// each exact case (the words before the value stay; pinned costs too)
    /// and its second pass.
    fn check_f_b11b_shape(shape: usize, exact: &[(String, String)]) {
        for seed in 0..40u64 {
            let g = Gen::new(seed * 1000 + 13 + shape as u64);
            let (planted, secret, rule) = fake_f_b11b(shape, &g);
            for input in contexts(&planted) {
                let (out, counts) = text_of(&input);
                assert!(leaks(&out, &secret).is_none(), "shape {shape} seed {seed}: {input:?} -> {out:?}");
                assert!(!counts.is_empty(), "shape {shape} seed {seed}: {input:?}");
            }
            let (_, counts) = text_of(&planted);
            assert!(counts.iter().any(|(id, n)| *id == rule && *n >= 1), "shape {shape} seed {seed}: {planted:?} {counts:?}");
        }
        for (input, output) in exact {
            assert_eq!(&text_of(input).0, output, "shape {shape}: {input:?}");
            assert_eq!(&text_of(output).0, output, "shape {shape}, a second pass: {input:?}");
        }
    }

    #[test]
    fn f_b11b_an_escaped_json_value_goes_and_the_name_stays() {
        let v = made_up(130);
        let exact = pairs(&[
            (&format!("{{\\\"password\\\":\\\"{v}\\\"}}"), "{\\\"password\\\":\\\"[REDACTED]\\\"}"),
            (&format!("{{\\\"user\\\": \\\"a\\\", \\\"api_key\\\": \\\"{v} x\\\"}}"), "{\\\"user\\\": \\\"a\\\", \\\"api_key\\\": \\\"[REDACTED]\\\"}"),
            (&format!("export PASSWORD=\\\"{v}\\\""), "export PASSWORD=\\\"[REDACTED]\\\""),
            // A `key-assignment` name takes an escaped value of its shape too.
            (&format!("{{\\\"signing_key\\\":\\\"{v}9\\\"}}"), "{\\\"signing_key\\\":\\\"[REDACTED]\\\"}"),
            // Cost, pinned: a bare value after an escaped name goes, as it
            // does after a plain JSON name (`"token": {`).
            ("#[doc = \"  \\\"token\\\": {\"]", "#[doc = \"  \\\"token\\\": [REDACTED]\"]"),
        ]);
        check_f_b11b_shape(0, &exact);
    }

    #[test]
    fn f_b11b_a_php_arrow_value_goes_and_the_key_stays() {
        let v = made_up(131);
        let exact = pairs(&[
            (&format!("'password' => '{v}',"), "'password' => '[REDACTED]',"),
            (&format!("\"db_password\"=>\"{v} x\""), "\"db_password\"=>\"[REDACTED]\""),
            // Cost, pinned: a message under a secret name (a Laravel
            // language file).
            ("    'password' => 'The provided password is incorrect.',", "    'password' => '[REDACTED]',"),
        ]);
        check_f_b11b_shape(1, &exact);
    }

    #[test]
    fn f_b11b_a_ruby_arrow_value_goes_and_the_symbol_stays() {
        let v = made_up(132);
        let exact = pairs(&[
            (&format!("{{ :password => \"{v}\" }}"), "{ :password => \"[REDACTED]\" }"),
            (&format!("Faraday.new(url, :api_key=>'{v} x')"), "Faraday.new(url, :api_key=>'[REDACTED]')"),
        ]);
        check_f_b11b_shape(2, &exact);
    }

    #[test]
    fn f_b11b_an_xml_element_s_text_goes_and_the_tags_stay() {
        let v = made_up(133);
        let exact = pairs(&[
            (&format!("<password>{v}</password>"), "<password>[REDACTED]</password>"),
            (&format!("<ns:Password>\n    {v} x\n  </ns:Password>"), "<ns:Password>\n    [REDACTED]\n  </ns:Password>"),
            // Costs, pinned: a secret's name in a tag of that name, and a
            // number under a name holding a secret word.
            ("logged in as <secret>PW</secret>", "logged in as <secret>[REDACTED]</secret>"),
            ("<MinimumPasswordLength>14</MinimumPasswordLength>", "<MinimumPasswordLength>[REDACTED]</MinimumPasswordLength>"),
        ]);
        check_f_b11b_shape(3, &exact);
    }

    #[test]
    fn f_b11b_a_dotnet_app_setting_s_value_goes_and_the_key_stays() {
        let v = made_up(134);
        let exact = pairs(&[
            (&format!("<add key=\"DbPassword\" value=\"{v}\"/>"), "<add key=\"DbPassword\" value=\"[REDACTED]\"/>"),
            (&format!("<add key='ApiKey'\n     value='{v} x' />"), "<add key='ApiKey'\n     value='[REDACTED]' />"),
        ]);
        check_f_b11b_shape(4, &exact);
    }

    #[test]
    fn f_b11b_a_camel_case_key_name_s_value_goes_after_a_colon() {
        let v = made_up(135);
        let exact = pairs(&[
            (&format!("\"authKey\": \"{v}1\""), "\"authKey\": \"[REDACTED]\""),
            (&format!("{{webhookSigningKey: '{v}2'}}"), "{webhookSigningKey: '[REDACTED]'}"),
            // Cost, pinned: a type with a digit after such a name (1 line of
            // the cargo registry).
            ("pub const MsV1_0DecryptDpapiMasterKey: MSV1_0_PROTOCOL_MESSAGE_TYPE = 20i32;", "pub const MsV1_0DecryptDpapiMasterKey: [REDACTED] = 20i32;"),
        ]);
        check_f_b11b_shape(5, &exact);
    }

    #[test]
    fn f_b11b_a_camel_case_key_name_s_value_goes_after_an_equals_sign() {
        let v = made_up(136);
        let exact = pairs(&[
            (&format!("signingKey = \"{v}3\""), "signingKey = \"[REDACTED]\""),
            (&format!("const sharedKey = '{v}4';"), "const sharedKey = '[REDACTED]';"),
        ]);
        check_f_b11b_shape(6, &exact);
    }

    #[test]
    fn f_b11b_a_laravel_app_key_goes_and_its_prefix_stays() {
        let v = made_up(137);
        let b64 = format!("{v}{v}+{}=", &v[..10]);
        let exact = vec![
            (format!("APP_KEY=base64:{b64}"), "APP_KEY=base64:[REDACTED]".to_string()),
            (format!("APP_KEY=\"base64:{b64}\""), "APP_KEY=\"base64:[REDACTED]\"".to_string()),
        ];
        check_f_b11b_shape(7, &exact);
    }

    #[test]
    fn f_b11b_a_python_auth_pair_s_password_goes_and_the_user_stays() {
        let v = made_up(138);
        let exact = pairs(&[
            (&format!("requests.get(url, auth=(\"user\", \"{v}\"))"), "requests.get(url, auth=(\"user\", \"[REDACTED]\"))"),
            (&format!("auth=HTTPDigestAuth('user', '{v} x')"), "auth=HTTPDigestAuth('user', '[REDACTED]')"),
            (&format!("auth=(\n    USER,\n    \"{v}\",\n)"), "auth=(\n    USER,\n    \"[REDACTED]\",\n)"),
            // A secret name glued before `.auth`: `secret-assignment` takes
            // `(USER` (as on `main`), and the password is still found.
            (&format!("self.credentials.auth = (USER, \"{v}\")"), "self.credentials.auth = [REDACTED], \"[REDACTED]\")"),
        ]);
        check_f_b11b_shape(8, &exact);
    }

    #[test]
    fn f_b11b_a_yaml_block_goes_whole_and_the_header_stays() {
        // On `main` the `|` was taken for the value: the block's lines were
        // stored while the trace counted a redaction. The block is its own
        // rule, `yaml-secret-block`, as its match starts a line before its
        // secret: in `secret-assignment` the search after it would skip
        // the header's comment, and a value written there.
        let v = made_up(139);
        let exact = pairs(&[
            (&format!("password: |\n  {v}\n  {v}x\nother: 1"), "password: |\n  [REDACTED]\nother: 1"),
            (&format!("stringData:\n  db_password: >-\n    {v}\n\n    {v}y\n  user: app"), "stringData:\n  db_password: >-\n    [REDACTED]\n  user: app"),
            (&format!("- name: x\n  - password: |\n      {v}\n  - next"), "- name: x\n  - password: |\n      [REDACTED]\n  - next"),
            // A tag or an anchor before the header (YAML 1.2.2 section 6.9,
            // node properties) does not hide the block; `secret-assignment`
            // takes the tag, as on `main`.
            (&format!("password: !!str |\n  {v}\nx: 1"), "password: [REDACTED] |\n  [REDACTED]\nx: 1"),
            // A value in the header's comment is found by its own rule.
            (&format!("password: |  # api_key={v}9\n  {v}\nx: 1"), "password: |  # api_key=[REDACTED]\n  [REDACTED]\nx: 1"),
        ]);
        check_f_b11b_shape(9, &exact);
        assert_eq!(text_of(&format!("password: |\n  {v}\n")).1, vec![("yaml-secret-block", 1)]);
    }

    #[test]
    fn f_b11b_f_b11a_s_shapes_with_escaped_quotes_go() {
        let v = made_up(140);
        let exact = pairs(&[
            (&format!("$ mysql -u root -p\\\"{v}\\\" app"), "$ mysql -u root -p\\\"[REDACTED]\\\" app"),
            (&format!("{{\"command\": \"mysql -u root -p\\\"{v}\\\" app\"}}"), "{\"command\": \"mysql -u root -p\\\"[REDACTED]\\\" app\"}"),
            (&format!("curl -u \\\"admin:{v}\\\" https://x.test"), "curl -u \\\"admin:[REDACTED]\\\" https://x.test"),
            (&format!("curl -u admin:\\\"{v}\\\" https://x.test"), "curl -u admin:\\\"[REDACTED]\\\" https://x.test"),
            (&format!("IDENTIFIED BY \\\"{v}\\\""), "IDENTIFIED BY \\\"[REDACTED]\\\""),
            (&format!("\"machine h.test login u password \\\"{v}\\\"\""), "\"machine h.test login u password \\\"[REDACTED]\\\"\""),
            (&format!("tool --password \\\"{v}\\\""), "tool --password \\\"[REDACTED]\\\""),
            // A program after a double quote is a command's program, so
            // F-B11a's stated miss `ssh host "mysql -p…"` goes too.
            (&format!("ssh db1 \"mysql -u root -p{v} app\""), "ssh db1 \"mysql -u root -p[REDACTED] app\""),
            // Cost, pinned: prose quoting such a command before another
            // double quote on the line.
            ("Use \"mysql -u root -p\" and \"mysqldump\".", "Use \"mysql -u root -p\"[REDACTED]\"mysqldump\"."),
        ]);
        check_f_b11b_shape(10, &exact);
    }

    /// Not a test. `redact`'s search loop without the term that starts the
    /// next search at a match's secret (F-51.3b), reading every named group,
    /// as in F-B11a's property test.
    fn redact_without_the_term(text: &str, rules: &[(&'static str, regex::Regex)]) -> (String, Vec<(&'static str, usize)>) {
        // F-B11e1's senior review r2, finding C: after a bare value that
        // `main`'s first character would not take (`-`, `=`, a `\`, or,
        // in `wrapped-mysql-password`, a space outside ASCII), these
        // rules read the rest of the command again from the match's start
        // with `main`'s first character, as `main` did; the later secret
        // goes, and is counted unless one of the rule's own matches took
        // it. As on `main`, no such search starts before the last secret
        // it found.
        const MAIN_STARTS: [(&str, &str, &str); 3] = [
            ("curl-user-password", r#"(?P<u>(?:[^\s'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])"#, r#"(?P<u>[^\s'"<\[{$\\`=-]"#),
            ("mysql-password", r#"(?P<u>(?:[^\s'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])"#, r#"(?P<u>[^\s'"<\[{$\\`=-]"#),
            ("wrapped-mysql-password", r#"(?P<u>(?:[^ \t\n\r\f\x0B'"<\[{$\\`]|\\[!#%&(-/:-@\[\]-`{-~])"#, r#"(?P<u>[^\s'"<\[{$\\`=-]"#),
        ];
        let (mut counts, mut spans) = (Vec::new(), Vec::new());
        for (id, regex) in rules {
            let (mut found, mut at, mut reach, mut counted_to) = (0, 0, 0, 0);
            let variant = MAIN_STARTS.iter().find(|(rule, ..)| rule == id).map(|(_, new, old)| {
                assert_eq!(regex.as_str().matches(new).count(), 1, "{id}");
                regex::Regex::new(&regex.as_str().replacen(new, old, 1)).expect("compiles")
            });
            let (mut own, mut later, mut past) = (Vec::new(), Vec::new(), 0);
            while let Some(caps) = regex.captures_at(text, at) {
                let whole = caps.get(0).expect("group 0 is the match");
                let secret = regex.capture_names().flatten().find_map(|name| caps.name(name)).unwrap_or(whole);
                spans.push((secret.start(), secret.end()));
                if secret.end() > counted_to {
                    found += 1;
                    counted_to = secret.end();
                }
                if let Some(variant) = &variant {
                    own.push((secret.start(), secret.end()));
                    if caps.name("u") == Some(secret) && text[secret.start()..].starts_with(|c: char| matches!(c, '-' | '=' | '\\') || c.is_whitespace()) && whole.start() >= past {
                        if let Some(other) = variant.captures_at(text, whole.start()) {
                            let other_secret = variant.capture_names().flatten().find_map(|name| other.name(name)).expect("a secret");
                            if other.get(0).expect("group 0 is the match").start() == whole.start() && other_secret.start() >= secret.end() {
                                spans.push((other_secret.start(), other_secret.end()));
                                later.push((other_secret.start(), other_secret.end()));
                                past = other_secret.start();
                            }
                        }
                    }
                }
                reach = reach.max(whole.end());
                at = (whole.start() + 1).max(reach.saturating_sub(super::RESCAN_BYTES));
            }
            later.sort_unstable();
            later.dedup();
            found += later.iter().filter(|(start, end)| !own.iter().any(|(from, to)| from < end && start < to)).count();
            if found > 0 {
                counts.push((*id, found));
            }
        }
        spans.sort_unstable();
        let (mut out, mut kept_to) = (String::new(), 0);
        let mut open: Option<(usize, usize)> = None;
        for (start, end) in spans {
            match open {
                Some((from, to)) if start <= to => open = Some((from, to.max(end))),
                _ => {
                    if let Some((from, to)) = open {
                        out.push_str(&text[kept_to..from]);
                        out.push_str(REDACTED);
                        kept_to = to;
                    }
                    open = Some((start, end));
                }
            }
        }
        if let Some((from, to)) = open {
            out.push_str(&text[kept_to..from]);
            out.push_str(REDACTED);
            kept_to = to;
        }
        out.push_str(&text[kept_to..]);
        (out, counts)
    }

    #[test]
    fn f_b11b_starting_at_the_secret_finds_what_starting_before_it_finds() {
        // The property `redact`'s search loop relies on (F-51.3b), for the
        // branches F-B11b adds: a match that starts before a secret finds the
        // same secret or none. Glued layouts of the new shapes and F-B11a's,
        // with and without the term, give the same text and counts.
        let rules = compile(RULES).expect("the rules compile");
        let glue = ["", "", " ", "\t", "\n", "x", "_", ":", "=", "'", "\"", "-", "é", "\\\"", ", ", " => ", "<", ">", "$ "];
        let mut changed = 0;
        for seed in 0..3000u64 {
            let g = Gen::new(seed + 13_000);
            let mut input = String::new();
            for _ in 0..2 + g.below(4) {
                input.push_str(glue[g.below(glue.len())]);
                let planted = if g.below(4) == 0 { fake_f_b11a(g.below(8), &g).0 } else { fake_f_b11b(g.below(11), &g).0 };
                input.push_str(&planted);
            }
            let (text, counts) = text_of(&input);
            if text != input {
                changed += 1;
            }
            assert_eq!((text, counts), redact_without_the_term(&input, &rules), "seed {seed}: {input:?}");
        }
        assert!(changed >= 2900, "{changed}");
    }

    #[test]
    fn f_b11b_a_value_between_two_of_the_same_shape_is_not_hidden() {
        // F-B11a's lesson: a branch whose match starts at a word before its
        // secret can hide a value of the same rule between that word and the
        // secret. Two values of each new shape on one text, with a value of
        // another listed rule between them, glued in turn by nothing, a
        // space and a line break: none of the three may survive.
        for shape in 0..11 {
            for seed in 0..60u64 {
                let g = Gen::new(seed * 31 + 700 + shape as u64);
                let (first, first_secret, _) = fake_f_b11b(shape, &g);
                let (second, second_secret, _) = fake_f_b11b(shape, &g);
                let other = EXPECTED[g.below(EXPECTED.len())];
                let (middle, middle_secret) = fake(other, &g);
                let glue = ["", " ", "\n"][g.below(3)];
                let input = format!("{first}{glue}{middle}{glue}{second}");
                let out = text_of(&input).0;
                for secret in [&first_secret, &middle_secret, &second_secret] {
                    assert!(leaks(&out, secret).is_none(), "shape {shape} seed {seed} ({other}): {input:?} -> {out:?}");
                }
            }
        }
    }

    #[test]
    fn f_b11b_long_runs_of_the_new_words_are_searched_in_bounded_time() {
        // The new branches start at `=>`, `<`, `key=`, `auth=(`, a `Key`
        // name, `base64:`, `\"` or a YAML header; 256 KiB runs of those
        // words with no value must not cost a search per word to the end of
        // the run.
        for unit in ["'password' => x ", "<password> ", "authKey\" ", "password: |\n", "  password: |\n    ", "\\\" ", "\\\"password\\\":\\\" ", "key=\"DbPassword\" ", "auth=(u, ", "APP_KEY=base64:"] {
            let input = unit.repeat(256 * 1024 / unit.len());
            let started = std::time::Instant::now();
            let _ = text_of(&input);
            assert!(started.elapsed() < std::time::Duration::from_secs(5), "{unit:?}: {:?}", started.elapsed());
        }
    }

    #[test]
    fn f_b11b_near_misses_come_back_byte_for_byte() {
        // For each F-B11b shape, what it must not take: no value, a value
        // that is not a literal (a variable, a call, a placeholder), a name
        // that holds no secret word, and prose. Each comes back byte for
        // byte with no count, on `main` and after the rules.
        let v = made_up(141);
        let near: Vec<String> = vec![
            // 0 escaped JSON
            "{\\\"password\\\":\\\"\\\"}".into(),
            format!("{{\\\"user\\\":\\\"{v}\\\",\\\"tokens\\\":\\\"{v}\\\"}}"),
            // 1 PHP
            "'password' => $request->password,".into(),
            "'password' => '',".into(),
            "return ['tokens' => 'many', 'max_tokens' => '4096'];".into(),
            // 2 Ruby, and Rust match arms that map a variant to a string
            ":password => params[:password]".into(),
            "Error::Token => \"Token\",".into(),
            "ClientEarlyTrafficSecret => \"c e traffic\",".into(),
            "password => 'x'".into(),
            // 3 XML
            "the <password> tag".into(),
            "<password/> and <password></password>".into(),
            "<xs:element name=\"password\" type=\"xs:string\"/>".into(),
            "<password>${env.DB_PASSWORD}</password>".into(),
            "<p>Put it in the <password> element.</p>".into(),
            // 4 .NET
            "<add key=\"Timeout\" value=\"30\"/>".into(),
            "<add key=\"DbPassword\" value=\"\"/>".into(),
            // 5 and 6: a camel-case `Key` name whose word is not on the list,
            // or a value not of a key's shape
            "\"cacheKey\": \"AbCdEfGh12345678Zq9xWv8u\"".into(),
            "\"publicKey\": \"MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE\"".into(),
            "primaryKey = \"AbCdEfGh12345678Zq9x\"".into(),
            "\"authKey\": \"short1\"".into(),
            "\"authKey\": \"${AUTH_KEY}\"".into(),
            "signingKey = getKey(kid)".into(),
            // 7 Laravel
            "APP_KEY=".into(),
            "APP_KEY=base64:".into(),
            "'key' => env('APP_KEY'),".into(),
            // 8 Python
            "auth=(\"user\", password)".into(),
            "auth=HTTPBasicAuth(user, pw)".into(),
            "oauth=(\"a\", \"b\") author=(\"x\", \"y\")".into(),
            // 9 YAML
            "password: |".into(),
            "password: >\n".into(),
            "description: |\n  the password is rotated monthly\nnext: 1".into(),
            // 10 escaped quotes
            "curl -u \\\"admin\\\" https://x.test".into(),
            "mysql -u root -p\\\"\\\" app".into(),
            "IDENTIFIED BY \\\"\\\"".into(),
        ];
        for input in near {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11b_near_misses_are_redacted_as_before() {
        // Must not (F-B11): no more redaction than on `main` (`d03224d`) on
        // F-B14's near misses and on the forms F-B11b's new words are next
        // to. Each output here is what `main` returns.
        for (input, output, counts) in [
            ("task_test_RunnerHarness", "ta[REDACTED]", vec![("stripe-key", 1)]),
            ("token:refresh_success", "token:[REDACTED]", vec![("secret-assignment", 1)]),
            ("password: string;", "password: [REDACTED];", vec![("secret-assignment", 1)]),
            ("Token => 1", "Token => 1", vec![]),
            ("PWD=/some/dir", "PWD=/some/dir", vec![]),
            ("password: \"\"", "password: \"\"", vec![]),
            ("password: null", "password: [REDACTED]", vec![("secret-assignment", 1)]),
            ("password?: string", "password?: string", vec![]),
            ("the <password> tag", "the <password> tag", vec![]),
            ("<xs:element name=\"password\" type=\"xs:string\"/>", "<xs:element name=\"password\" type=\"xs:string\"/>", vec![]),
            ("cacheKey=AbCdEfGh12345678Zq9xWv8u", "cacheKey=AbCdEfGh12345678Zq9xWv8u", vec![]),
        ] {
            assert_eq!(text_of(input), (output.to_string(), counts), "{input:?}");
        }
    }

    /// Not a test. One planted shape from F-B11b's attack round
    /// (2026-12-25), its secret and the rule that must count it, as
    /// `fake_f_b11b`: 0 a YAML block behind a diff, `cat -n` or `grep -n`
    /// line prefix; 1 an XML element named by a `name` or `key` attribute;
    /// 2 a `key-assignment` name before `=>`; 3 the new Python forms; 4 an
    /// escaped JSON value holding an escaped quote; 5 an XML tag with a
    /// space before `>`; 6 a listed `…Key` word at a capital, `_` or `.`.
    fn fake_attack_round(shape: usize, g: &Gen) -> (String, String, &'static str) {
        const REST: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#%&*+-./:;=?@^_|~,";
        let pick = |g: &Gen, items: &[&str]| items[g.below(items.len())].to_string();
        let value = format!("{}{}", g.text(ALNUM, 1), g.text(REST, 11 + g.below(30)));
        let mut key = g.text("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-+/=", 15 + g.below(30));
        key.insert(g.below(key.len() + 1), char::from(b'0' + g.below(10) as u8));
        match shape {
            0 => {
                let name = pick(g, &["password", "db_password", "client_secret", "\"api_key\""]);
                let header = pick(g, &["|", "|-", ">", ">-", "|2", "!!str |", "&pw >-"]);
                let more = g.text(ALNUM, 12);
                let text = match g.below(4) {
                    0 => format!("db:\n+  {name}: {header}\n+    {value}\n+    {more}\n   user: app\n"),
                    1 => format!("@@ -3,3 +3,3 @@\n   {name}: {header}\n-    {value}\n+    {more}\n"),
                    2 => format!("     1\tdb:\n     2\t  {name}: {header}\n     3\t    {value}\n     4\t    {more}\n     5\t  user: app\n"),
                    _ => format!("$ grep -n -A2 {name} config.yml\nconfig.yml:12:  {name}: {header}\nconfig.yml-13-    {value}\nconfig.yml-14-    {more}\n"),
                };
                (text, format!("{value}\n{more}"), "yaml-secret-block")
            }
            1 => {
                let name = pick(g, &["password", "DbPassword", "hibernate.connection.password", "javax.persistence.jdbc.password", "ApiToken"]);
                let text = match g.below(4) {
                    0 => format!("<property name=\"{name}\" value=\"{value}\"/>"),
                    1 => format!("<entry key=\"{name}\">{value}</entry>"),
                    2 => format!("<setting name=\"{name}\" serializeAs=\"String\">\n  <value>{value}</value>\n</setting>"),
                    _ => format!("<add key=\"{name}\" xdt:Transform=\"Replace\" value='{value}'/>"),
                };
                (text, value, "secret-assignment")
            }
            2 => {
                let name = pick(g, &["signing_key", "encryption_key", "hmac_key", "authKey", "webhookSigningKey"]);
                let text = match g.below(3) {
                    0 => format!("'{name}' => '{key}',"),
                    1 => format!("{{ :{name} => \"{key}\" }}"),
                    _ => format!("$c = [\"{name}\"=>\"{key}\"];"),
                };
                (text, key, "key-assignment")
            }
            3 => {
                let q = pick(g, &["\"", "'"]);
                let text = match g.below(5) {
                    0 => format!("client = httpx.Client(auth=httpx.BasicAuth(\"u\", {q}{value}{q}))"),
                    1 => format!("r = requests.get(url, auth=(os.environ['API_USER'], {q}{value}{q}))"),
                    2 => format!("r = requests.get(url, auth=(os.getenv(\"API_USER\"), r{q}{value}{q}))"),
                    3 => format!("r = requests.get(url, auth=(\"John Doe\", {q}{value}{q}))"),
                    _ => format!("a = aiohttp.BasicAuth(login, {q}{value}{q})"),
                };
                (text, value, "python-auth-password")
            }
            4 => {
                let (a, b) = (g.text(ALNUM, 6 + g.below(10)), g.text(ALNUM, 12 + g.below(10)));
                let name = pick(g, &["password", "api_key", "client_secret"]);
                (format!("{{\\\"user\\\":\\\"u1\\\",\\\"{name}\\\":\\\"{a}\\\\\\\"{b}\\\"}}"), format!("{a}\\\\\\\"{b}"), "secret-assignment")
            }
            5 => {
                let name = pick(g, &["password", "Password", "db.password", "client_secret"]);
                let text = match g.below(2) {
                    0 => format!("<{name} >{value}</{name} >"),
                    _ => format!("<server>\n  <ns:{name}\t>\n    {value}\n  </ns:{name}>\n</server>"),
                };
                (text, value, "secret-assignment")
            }
            _ => {
                let name = pick(g, &["appSigningKey", "stripeWebhookKey", "my_authKey", "HMACKey", "config.encryptionKey"]);
                let text = match g.below(2) {
                    0 => format!("{name} = \"{key}\";"),
                    _ => format!("{{\"{name}\": \"{key}\"}}"),
                };
                (text, key, "key-assignment")
            }
        }
    }

    /// Not a test. `check_f_b11b_shape` for one of `fake_attack_round`'s
    /// shapes: 40 fakes in the 8 contexts, then each exact case and its
    /// second pass.
    fn check_attack_round_shape(shape: usize, exact: &[(String, String)]) {
        for seed in 0..40u64 {
            let g = Gen::new(seed * 1000 + 17 + shape as u64);
            let (planted, secret, rule) = fake_attack_round(shape, &g);
            for input in contexts(&planted) {
                let (out, counts) = text_of(&input);
                assert!(leaks(&out, &secret).is_none(), "shape {shape} seed {seed}: {input:?} -> {out:?}");
                assert!(!counts.is_empty(), "shape {shape} seed {seed}: {input:?}");
            }
            let (_, counts) = text_of(&planted);
            assert!(counts.iter().any(|(id, n)| *id == rule && *n >= 1), "shape {shape} seed {seed}: {planted:?} {counts:?}");
        }
        for (input, output) in exact {
            assert_eq!(&text_of(input).0, output, "shape {shape}: {input:?}");
            assert_eq!(&text_of(output).0, output, "shape {shape}, a second pass: {input:?}");
        }
    }

    /// Not a test. The attack round's slow input (S1): 1,000,000 bytes of
    /// YAML-like lines, nine in ten a secret name and a block header (tags
    /// and anchors among them) at an indent of 0 to 17, one in ten blank.
    fn yaml_headers_megabyte(seed: u64, lead: &str) -> String {
        let names = ["password", "token", "api_key", "'passwd'", "client_secret.v"];
        let headers = ["|", ">", "|-", ">+2", "|2-", "!!str |", "&a >", "| # c"];
        let g = Gen::new(seed);
        let mut text = String::new();
        while text.len() < 1_000_000 {
            if g.below(10) > 0 {
                text.push_str(lead);
                text.push_str(&" ".repeat(g.below(18)));
                text.push_str(names[g.below(names.len())]);
                text.push_str(": ");
                text.push_str(headers[g.below(headers.len())]);
            }
            text.push('\n');
        }
        text.truncate(1_000_000);
        text
    }

    #[test]
    fn f_b11b_attack_round_yaml_headers_with_tags_and_anchors_are_searched_in_bounded_time() {
        // S1 (attack round, 2026-12-25): a megabyte of secret-named block
        // headers took the branch 3.4 s as a prompt and 7.6 to 9.2 s as a
        // tool result (`main`: 0.23 to 0.46 s), past the hook's 5 s. The
        // cost was the YAML rule's 16 column branches searched from every
        // line, each match's groups then read over its whole block. Each
        // input here, a quarter of a megabyte (the cost is per header line),
        // must take under 5 s in a debug build.
        let staircase = |lead: &str, header: &str| -> String {
            let unit: String = (0..18).map(|i| format!("{lead}{}password: {header}\n{lead}{}v\n", " ".repeat(i), " ".repeat(i + 1))).collect();
            let mut text = unit.repeat(256 * 1024 / unit.len() + 1);
            text.truncate(256 * 1024);
            text
        };
        for (name, input) in [
            ("the attacker's mix", yaml_headers_megabyte(35, "")[..256 * 1024].to_string()),
            ("the mix behind `+`", yaml_headers_megabyte(36, "+")[..256 * 1024].to_string()),
            ("a staircase of `!!str |`", staircase("", "!!str |")),
            ("a staircase of `|`", staircase("", "|")),
            ("a staircase behind `+`", staircase("+", "!!str |")),
            ("a staircase behind `cat -n`", staircase("     7\t", "&a >")),
        ] {
            let started = std::time::Instant::now();
            let _ = text_of(&input);
            assert!(started.elapsed() < std::time::Duration::from_secs(5), "{name}: {:?}", started.elapsed());
        }
    }

    #[test]
    fn f_b11b_attack_round_yaml_search_finds_what_the_rule_s_regex_finds() {
        // S1's fix runs `yaml-secret-block`'s regex only from the line
        // starts a header search finds, and reads its groups over the first
        // lines of a match. On random YAML-like texts (indents 0 to 18,
        // diff, `cat -n` and `grep -n` prefixes, tags, blank lines, tabs),
        // `redact` with that rule alone gives the text and counts the plain
        // search loop gives with the rule's regex.
        let rules: Vec<(&'static str, regex::Regex)> = compile(RULES).expect("the rules compile").into_iter().filter(|(id, _)| *id == "yaml-secret-block").collect();
        let leads = ["", "", "", "+", "-", " ", "     3\t", "config.yml:12:", "config.yml-13-", "12:", "7-"];
        let names = ["password", "Token", "api_key", "'passwd'", "\"secret\"", "- password", "user", "x"];
        let headers = ["|", ">", "|-", ">+2", "|2-", "!!str |", "&a >", "| # c", "x", ""];
        let mut matched = 0;
        for seed in 0..400u64 {
            let g = Gen::new(seed + 25_000);
            let mut input = String::new();
            for _ in 0..20 + g.below(60) {
                input.push_str(leads[g.below(leads.len())]);
                input.push_str(&" ".repeat(g.below(19)));
                match g.below(4) {
                    0 | 1 => input.push_str(&format!("{}: {}", names[g.below(names.len())], headers[g.below(headers.len())])),
                    2 => input.push_str(&g.text(ALNUM, g.below(12))),
                    _ => input.push_str(["", "\t", " \t", "- x"][g.below(4)]),
                }
                input.push_str(["\n", "\n", "\n", "\r\n"][g.below(4)]);
            }
            let real = match redact_with(&input, Some(&rules)) {
                Redacted::Text { text, counts } => (text, counts),
                other => panic!("seed {seed}: {other:?}"),
            };
            if real.0 != input {
                matched += 1;
            }
            assert_eq!(real, redact_without_the_term(&input, &rules), "seed {seed}: {input:?}");
        }
        assert!(matched >= 300, "{matched}");
    }

    #[test]
    fn f_b11b_attack_round_a_yaml_block_behind_a_line_prefix_goes() {
        // L1: a block behind a diff marker (`+`, `-`, or a context line's
        // space), a `cat -n` number and tab, or a `grep -n` prefix
        // (`file:12:`, and `file-13-` for a context line) on the header and
        // on each block line. `main` took the `|` and counted it; the branch
        // stored these and counted nothing. A prefix on the header asks for
        // one on each block line, so a sibling without one stays.
        let v = made_up(150);
        let exact = pairs(&[
            (&format!("db:\n+  password: |\n+    {v}\n   user: app\n"), "db:\n+  password: |\n+    [REDACTED]\n   user: app\n"),
            (&format!("db:\n-  password: |\n-    {v}\n   user: app\n"), "db:\n-  password: |\n-    [REDACTED]\n   user: app\n"),
            (&format!(" db:\n   password: |\n+    {v}\n"), " db:\n   password: |\n+    [REDACTED]\n"),
            (&format!("@@ -3,3 +3,3 @@\n   password: |\n-    {v}\n+    {v}Z\n"), "@@ -3,3 +3,3 @@\n   password: |\n-    [REDACTED]\n"),
            (&format!("     1\tdb:\n     2\t  password: |\n     3\t    {v}\n     4\t  user: app\n"), "     1\tdb:\n     2\t  password: |\n     3\t    [REDACTED]\n     4\t  user: app\n"),
            (&format!("config.yml:12:  password: |\nconfig.yml-13-    {v}\n"), "config.yml:12:  password: |\nconfig.yml-13-    [REDACTED]\n"),
            (&format!("12:  password: |\n13-    {v}\n14-  user: app\n"), "12:  password: |\n13-    [REDACTED]\n14-  user: app\n"),
            // A name at column 16 is read as a context line's space and 15.
            (&format!("                password: |\n                  {v}\n"), "                password: |\n                  [REDACTED]\n"),
        ]);
        check_attack_round_shape(0, &exact);
        for near in ["db:\n+  password: |\n+  user: app\n", "  password: |\n  - item\n", "db:\n+  description: |\n+    the password is rotated\n"] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
    }

    #[test]
    fn f_b11b_attack_round_an_attribute_named_xml_value_goes() {
        // L2: a `name` or `key` attribute holding a secret name, then a
        // `value` attribute or the element's text (Spring, JPA, Hibernate,
        // Java properties XML, .NET settings), with other attributes between
        // and either quotes on each.
        let v = made_up(151);
        let exact = pairs(&[
            (&format!("<property name=\"password\" value=\"{v}\"/>"), "<property name=\"password\" value=\"[REDACTED]\"/>"),
            (&format!("<property name=\"javax.persistence.jdbc.password\" value=\"{v}\"/>"), "<property name=\"javax.persistence.jdbc.password\" value=\"[REDACTED]\"/>"),
            (&format!("<property name=\"hibernate.connection.password\">{v}</property>"), "<property name=\"hibernate.connection.password\">[REDACTED]</property>"),
            (&format!("<entry key=\"password\">{v}</entry>"), "<entry key=\"password\">[REDACTED]</entry>"),
            (&format!("<setting name=\"DbPassword\" serializeAs=\"String\">\n  <value>{v}</value>\n</setting>"), "<setting name=\"DbPassword\" serializeAs=\"String\">\n  <value>[REDACTED]</value>\n</setting>"),
            (&format!("<add key=\"DbPassword\" xdt:Transform=\"Replace\" value=\"{v}\"/>"), "<add key=\"DbPassword\" xdt:Transform=\"Replace\" value=\"[REDACTED]\"/>"),
            (&format!("<add key=\"DbPassword\" value='{v}'/>"), "<add key=\"DbPassword\" value='[REDACTED]'/>"),
        ]);
        check_attack_round_shape(1, &exact);
        for near in [
            "<input type=\"password\" name=\"password\" value=\"\">",
            "<input name=\"password\" value=\"{{ form.password }}\">",
            "<field name=\"password\" widget=\"password\"/>",
            "<property name=\"password\" value=\"${db.password}\"/>",
            "<xs:element name=\"password\" type=\"xs:string\"/>",
        ] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
    }

    #[test]
    fn f_b11b_attack_round_a_key_name_s_arrow_value_goes() {
        // L3: `key-assignment` takes `=>` as `secret-assignment` does: after
        // a quoted name or a Ruby symbol, a quoted value only.
        let k = format!("{}9", made_up(152));
        let exact = pairs(&[
            (&format!("'signing_key' => '{k}',"), "'signing_key' => '[REDACTED]',"),
            (&format!("'encryption_key' => '{k}',"), "'encryption_key' => '[REDACTED]',"),
            (&format!("{{ :hmac_key => \"{k}\" }}"), "{ :hmac_key => \"[REDACTED]\" }"),
            (&format!("'authKey' => '{k}',"), "'authKey' => '[REDACTED]',"),
            (&format!("config.x = {{ :signing_key => \"{k}\" }}"), "config.x = { :signing_key => \"[REDACTED]\" }"),
        ]);
        check_attack_round_shape(2, &exact);
        for near in ["'signing_key' => env('SIGNING_KEY'),", "Key => 1", "'signing_key' => 'short',"] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
    }

    #[test]
    fn f_b11b_attack_round_more_python_auth_forms_go() {
        // L6: `BasicAuth(` and `DigestAuth(` with or without `HTTP` before
        // them (httpx, aiohttp), a call or a subscript as the user, a user
        // in quotes holding a space, and a raw string as the password.
        let v = made_up(153);
        let exact = pairs(&[
            (&format!("httpx.BasicAuth(\"u\",\"{v}\")"), "httpx.BasicAuth(\"u\",\"[REDACTED]\")"),
            (&format!("client = httpx.Client(auth=httpx.BasicAuth(\"u\", \"{v}\"))"), "client = httpx.Client(auth=httpx.BasicAuth(\"u\", \"[REDACTED]\"))"),
            (&format!("aiohttp.BasicAuth('user', '{v}')"), "aiohttp.BasicAuth('user', '[REDACTED]')"),
            (&format!("auth=httpx.DigestAuth('user', '{v}')"), "auth=httpx.DigestAuth('user', '[REDACTED]')"),
            (&format!("requests.get(url, auth=(os.environ['API_USER'], '{v}'))"), "requests.get(url, auth=(os.environ['API_USER'], '[REDACTED]'))"),
            (&format!("requests.get(url, auth=(os.getenv('API_USER'), '{v}'))"), "requests.get(url, auth=(os.getenv('API_USER'), '[REDACTED]'))"),
            (&format!("auth=(\"John Doe\", \"{v}\")"), "auth=(\"John Doe\", \"[REDACTED]\")"),
            (&format!("requests.get(url, auth=('u', r'{v}'))"), "requests.get(url, auth=('u', r'[REDACTED]'))"),
        ]);
        check_attack_round_shape(3, &exact);
        for near in ["HTTPProxyAuth(user, pw)", "BasicAuth(user, password)", "auth=(os.environ['U'], password)"] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
    }

    #[test]
    fn f_b11b_attack_round_an_escaped_value_takes_its_escaped_quotes() {
        // L5 (the part fixed here): in `{\"password\":\"ab\\\"…\"}` the
        // branch took `ab\\` and stored the rest. An escaped value reads
        // the escaped text pair by pair, so an inner `\"` (written `\\\"`)
        // is part of it, and an escaped backslash before the closing quote
        // still ends it.
        let v = made_up(154);
        let exact = pairs(&[
            (&format!("{{\\\"password\\\":\\\"ab\\\\\\\"{v}\\\"}}"), "{\\\"password\\\":\\\"[REDACTED]\\\"}"),
            (&format!("{{\\\"password\\\":\\\"{v}\\\\\\\\\\\",\\\"user\\\":\\\"bob\\\"}}"), "{\\\"password\\\":\\\"[REDACTED]\\\",\\\"user\\\":\\\"bob\\\"}"),
            (&format!("curl -u \\\"admin:{v}\\\\\\\"x\\\" https://x.test"), "curl -u \\\"admin:[REDACTED]\\\" https://x.test"),
        ]);
        check_attack_round_shape(4, &exact);
    }

    #[test]
    fn f_b11b_attack_round_an_xml_tag_with_a_space_before_its_end_goes() {
        // L8 (the part fixed here): `<password >…</password >`.
        let v = made_up(155);
        let exact = pairs(&[
            (&format!("<password >{v}</password >"), "<password >[REDACTED]</password >"),
            (&format!("<ns:Password\t>\n  {v}\n</ns:Password>"), "<ns:Password\t>\n  [REDACTED]\n</ns:Password>"),
        ]);
        check_attack_round_shape(5, &exact);
    }

    #[test]
    fn f_b11b_attack_round_a_listed_key_word_counts_only_at_a_word_start() {
        // R2: a listed word before `Key` counts when it starts the name,
        // follows `_`, `.` or `-`, or starts with a capital (a camel-case
        // word); not at the end of a longer word (`designKey`,
        // `observerKey`), which the branch redacted.
        let k = format!("{}9", made_up(156));
        let exact = pairs(&[
            (&format!("appSigningKey = \"{k}\";"), "appSigningKey = \"[REDACTED]\";"),
            (&format!("{{\"my_authKey\": \"{k}\"}}"), "{\"my_authKey\": \"[REDACTED]\"}"),
            (&format!("HMACKey: '{k}'"), "HMACKey: '[REDACTED]'"),
            (&format!("config.encryptionKey = \"{k}\";"), "config.encryptionKey = \"[REDACTED]\";"),
        ]);
        check_attack_round_shape(6, &exact);
        for near in [
            "designKey: \"header_logo_2024_v2x\", observerKey: \"obs_2024_main_queue\"",
            "resignKey = \"Ab12345678901234567\"",
            "sublicenseKey: 'Ab12345678901234567'",
        ] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
    }

    #[test]
    fn f_b11b_attack_round_laravel_validation_rules_stay() {
        // R1: a `=>` value made only of Laravel validation rule names
        // (https://laravel.com/docs/12.x/validation, "Available Validation
        // Rules", read live 2026-12-25), each with or without `:` and its
        // parameters, joined by `|`, is a rule list, not a password; `main`
        // kept it and the branch redacted it. A value with any other piece
        // still goes.
        let v = made_up(157);
        for near in [
            "$request->validate(['email' => 'required|email', 'password' => 'required|string|min:8|confirmed']);",
            "'password' => 'required',",
            "\"password\" => \"nullable|string|max:255\",",
            "'password_confirmation' => 'required_with:password|same:password',",
            "{ :password => \"sometimes|different:old_password\" }",
            "'token' => 'required|uuid',",
        ] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
        for (input, output) in [
            (format!("'password' => 'required|{v}',"), "'password' => '[REDACTED]',"),
            (format!("'password' => '{v}|string',"), "'password' => '[REDACTED]',"),
        ] {
            assert_eq!(text_of(&input), (output.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11b_attack_round_react_element_text_in_braces_stays() {
        // An element named with a secret word whose text is a JSX
        // expression (`{children}`) is a component, not a value, as text
        // starting `${` is a placeholder; the branch redacted `{children}`.
        let v = made_up(158);
        for near in [
            "<TokenProvider>{children}</TokenProvider>",
            "<SecretContext.Provider>\n  {props.children}\n</SecretContext.Provider>",
            "<AuthTokenContext.Provider value={token}>{children}</AuthTokenContext.Provider>",
        ] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
        assert_eq!(text_of(&format!("<password>{v}</password>")).0, "<password>[REDACTED]</password>");
    }

    #[test]
    fn f_b11b_attack_round_a_bare_value_after_a_pipe_and_two_digits_goes() {
        // R3: `|12` is not a YAML block header (one indentation digit at
        // most, YAML 1.2.2 section 8.1.1), so a bare value may start with
        // it, as on `main`; `|2-` and `|-2` are headers and stay.
        for (input, output, counts) in [
            ("password=|12", "password=[REDACTED]", vec![("secret-assignment", 1)]),
            ("token=|--x", "token=[REDACTED]", vec![("secret-assignment", 1)]),
            ("password: |2-", "password: |2-", vec![]),
            ("password: |-2", "password: |-2", vec![]),
        ] {
            assert_eq!(text_of(input), (output.to_string(), counts), "{input:?}");
        }
    }

    #[test]
    fn f_b11b_attack_round_starting_at_the_secret_finds_what_starting_before_it_finds() {
        // The F-51.3b property for the forms this round adds, as F-B11b's
        // own test: glued layouts of the new shapes, F-B11b's and F-B11a's,
        // give the same text and counts with and without the term that
        // starts the next search at a match's secret.
        let rules = compile(RULES).expect("the rules compile");
        let glue = ["", "", " ", "\t", "\n", "x", "_", ":", "=", "'", "\"", "-", "é", "\\\"", ", ", " => ", "<", ">", "$ ", "+", "     9\t"];
        let mut changed = 0;
        for seed in 0..3000u64 {
            let g = Gen::new(seed + 27_000);
            let mut input = String::new();
            for _ in 0..2 + g.below(4) {
                input.push_str(glue[g.below(glue.len())]);
                let planted = match g.below(6) {
                    0 => fake_f_b11a(g.below(8), &g).0,
                    1 => fake_f_b11b(g.below(11), &g).0,
                    _ => fake_attack_round(g.below(7), &g).0,
                };
                input.push_str(&planted);
            }
            let (text, counts) = text_of(&input);
            if text != input {
                changed += 1;
            }
            assert_eq!((text, counts), redact_without_the_term(&input, &rules), "seed {seed}: {input:?}");
        }
        assert!(changed >= 2900, "{changed}");
    }

    #[test]
    fn f_b11b_attack_round_a_value_between_two_of_the_same_shape_is_not_hidden() {
        // F-B11a's lesson for the new forms: two values of each new shape on
        // one text, a value of another listed rule between them, glued by
        // nothing, a space and a line break: none of the three survives.
        for shape in 0..7 {
            for seed in 0..60u64 {
                let g = Gen::new(seed * 37 + 900 + shape as u64);
                let (first, first_secret, _) = fake_attack_round(shape, &g);
                let (second, second_secret, _) = fake_attack_round(shape, &g);
                let other = EXPECTED[g.below(EXPECTED.len())];
                let (middle, middle_secret) = fake(other, &g);
                let glue = ["", " ", "\n"][g.below(3)];
                let input = format!("{first}{glue}{middle}{glue}{second}");
                let out = text_of(&input).0;
                for secret in [&first_secret, &middle_secret, &second_secret] {
                    assert!(leaks(&out, secret).is_none(), "shape {shape} seed {seed} ({other}): {input:?} -> {out:?}");
                }
            }
        }
    }

    #[test]
    fn f_b11b_attack_round_a_block_after_an_anchor_in_any_script_goes() {
        // YAML 1.2.2 (https://yaml.org/spec/1.2.2/, read live 2026-12-25):
        // an anchor name is any run of `ns-anchor-char` ([102], `ns-char`
        // but the flow indicators), so not only ASCII; only a tag's
        // characters are ASCII ([39], [40]). The block after such an anchor
        // goes as after an ASCII one, in each line-prefix form, and, as for
        // an ASCII one (and on `main`), `secret-assignment` takes the tag or
        // anchor after the name as its bare value.
        let v = made_up(159);
        for (input, output) in [
            (format!("password: &\u{30a2}\u{30f3}\u{30ab}\u{30fc} |\n  {v}\n"), "password: [REDACTED] |\n  [REDACTED]\n".to_string()),
            (format!("db:\n  secret: &cl\u{e9} >-\n    {v}\n"), "db:\n  secret: [REDACTED] >-\n    [REDACTED]\n".to_string()),
            (format!("+  token: !!str &\u{e9}t\u{e9} |\n+    {v}\n"), "+  token: [REDACTED] &\u{e9}t\u{e9} |\n+    [REDACTED]\n".to_string()),
        ] {
            assert_eq!(text_of(&input), (output, vec![("secret-assignment", 1), ("yaml-secret-block", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11b_review_key_assignment_on_nested_names_costs_about_what_f51_12_s_pattern_did() {
        // B1 (senior review, 2026-12-25): a line of `api_key=` written 125
        // times, or `x_key=` 170 times, then `1` nests each match in the one
        // before (issue #247's class); F-51.12's own pattern already takes
        // seconds a megabyte there. Each nested match's groups are read over
        // the rest of the line, and that pass grows with the compiled
        // pattern: the attack round's `=>` branch, with its second name, 7
        // value copies and 15 groups, made `key-assignment` about 1.7 times
        // as slow. Pinned without a clock: the rule compiles in at most 1.3
        // times the size F-51.12's pattern (as `main` has it) needs, with no
        // more groups. (First written as a timing ratio, best of 5, which
        // failed once at a load average of 110; changed in a `test-change`.)
        let f51_12 = concat!(
            r#"(?i:[A-Za-z0-9_.-]*[_-]key)["']?[ \t]*(?:[:?+]?=[ \t]*|:[ \t]+|:)"#,
            r#"(?:"(?P<s>"#, key_value!(), r#"\.*)""#,
            r#"|'(?P<t>"#, key_value!(), r#"\.*)'"#,
            r#"|(?P<u>"#, key_value!(), r#"))"#,
        );
        let rule = RULES.iter().find(|rule| rule.id == "key-assignment").expect("the rule is listed").pattern;
        let smallest = |pattern: &str| {
            let (mut low, mut high) = (0usize, 1 << 24);
            while low < high {
                let mid = (low + high) / 2;
                if regex::RegexBuilder::new(pattern).size_limit(mid).build().is_ok() {
                    high = mid;
                } else {
                    low = mid + 1;
                }
            }
            low
        };
        let (ours, theirs) = (smallest(rule), smallest(f51_12));
        assert!(ours as f64 <= 1.3 * theirs as f64, "{ours} bytes against {theirs}");
        let groups = |pattern: &str| regex::Regex::new(pattern).expect("the pattern compiles").captures_len();
        assert!(groups(rule) <= groups(f51_12), "{} groups against {}", groups(rule), groups(f51_12));
    }

    #[test]
    fn f_b11b_review_element_text_is_read_only_inside_a_settings_element() {
        // B1 (c) and B2 (senior review, 2026-12-25). A `key` or `name`
        // attribute's element text is read only when the attribute is the
        // first of a `<property>`, `<prop>`, `<entry>`, `<setting>` or
        // `<constructor-arg>` start-tag (Spring, Hibernate, Java properties
        // XML, .NET settings, Log4j). So an Android string resource
        // (https://developer.android.com/guide/topics/resources/string-resource,
        // read live 2026-12-25: `<string name="string_name">text_string</string>`)
        // comes back byte for byte, as on `main`, and a line of
        // `key="token">` written 85 times nests no match.
        let v = made_up(160);
        let exact = pairs(&[
            (&format!("<property name=\"hibernate.connection.password\">{v}</property>"), "<property name=\"hibernate.connection.password\">[REDACTED]</property>"),
            (&format!("<entry key=\"password\">{v}</entry>"), "<entry key=\"password\">[REDACTED]</entry>"),
            (&format!("<setting name=\"DbPassword\" serializeAs=\"String\">\n  <value>{v}</value>\n</setting>"), "<setting name=\"DbPassword\" serializeAs=\"String\">\n  <value>[REDACTED]</value>\n</setting>"),
            (&format!("<property name=\"password\">\n  <value>{v}</value>\n</property>"), "<property name=\"password\">\n  <value>[REDACTED]</value>\n</property>"),
            (&format!("<prop key=\"hibernate.connection.password\">{v}</prop>"), "<prop key=\"hibernate.connection.password\">[REDACTED]</prop>"),
            (&format!("<constructor-arg name=\"password\"><value>{v}</value></constructor-arg>"), "<constructor-arg name=\"password\"><value>[REDACTED]</value></constructor-arg>"),
            (&format!("<Property name=\"password\">{v}</Property>"), "<Property name=\"password\">[REDACTED]</Property>"),
            (&format!("<beans:property\n    name=\"password\">{v}</beans:property>"), "<beans:property\n    name=\"password\">[REDACTED]</beans:property>"),
        ]);
        for (input, output) in &exact {
            assert_eq!(text_of(input), (output.clone(), vec![("secret-assignment", 1)]), "{input:?}");
        }
        for near in [
            "<string name=\"invalid_password\">Password must be at least 8 characters</string>",
            "<string name=\"prompt_password\">Password</string>",
            "<string name=\"forgot_password\">Forgot password?</string>",
            "<string name=\"token_expired\">Your session has expired</string>",
            "<string\n    name=\"invalid_password\"\n    >Password must be at least 8 characters</string>",
            "<data name=\"PasswordLabel\"><value>Password</value></data>",
        ] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
        for unit in ["key=\"token\">".repeat(85) + "</a>\n", "name=\"secret\">".repeat(78) + "</a>\n"] {
            let text = unit.repeat(256 * 1024 / unit.len());
            let started = std::time::Instant::now();
            assert_eq!(text_of(&text), (text.clone(), vec![]), "{:?}", &unit[..14]);
            assert!(started.elapsed() < std::time::Duration::from_secs(2), "{:?}: {:?}", &unit[..14], started.elapsed());
        }
    }

    #[test]
    fn f_b11b_review_laravel_casts_and_the_password_broker_stay() {
        // B2 (senior review, 2026-12-25): a `=>` value that is one of
        // Eloquent's cast types (https://laravel.com/docs/12.x/eloquent-mutators,
        // "Attribute Casting", read live 2026-12-25) is a cast, not a
        // password: the default `app/Models/User.php` holds
        // `'password' => 'hashed'` (https://github.com/laravel/laravel/blob/13.x/app/Models/User.php,
        // read live 2026-12-25). Nor is the value under the plural
        // `passwords` (Laravel 10's `config/auth.php`: `'passwords' =>
        // 'users'`). Both stay and are not counted; a password still goes.
        for near in [
            "'password' => 'hashed',",
            "'email_verified_at' => 'datetime',\n            'password' => 'hashed',",
            "'password_changed_at' => 'datetime',",
            "'two_factor_secret' => 'encrypted',",
            "'recovery_secret' => 'encrypted:array',",
            "'secret_answer' => 'string',",
            "'token_expires_at' => 'immutable_datetime',",
            "protected $casts = ['password' => \"hashed\"];",
            "'defaults' => [\n        'guard' => 'web',\n        'passwords' => 'users',\n    ],",
        ] {
            assert_eq!(text_of(near), (near.to_string(), vec![]), "{near:?}");
        }
        let v = made_up(161);
        let input = format!("'password' => '{v}',\n'password' => 'hashed',");
        assert_eq!(text_of(&input), ("'password' => '[REDACTED]',\n'password' => 'hashed',".to_string(), vec![("secret-assignment", 1)]));
    }

    #[test]
    fn f_b11b_review_only_xdt_transform_and_locator_are_passed_over() {
        // Minor 1 (senior review, 2026-12-25): the XML-Document-Transform
        // namespace "defines two attributes: Locator and Transform"
        // (https://learn.microsoft.com/en-us/previous-versions/aspnet/dd465326(v=vs.110),
        // read live 2026-12-25). Any other `xdt:` attribute between `key`
        // and `value` is not passed over, so a secret-named one keeps its
        // own redaction (F-51.3b).
        let (a, b) = (made_up(162), made_up(163));
        let input = format!("<add key=\"DbPassword\" xdt:Secret=\"{a}\" value=\"{b}\"/>");
        let out = text_of(&input).0;
        assert!(leaks(&out, &a).is_none(), "{out:?}");
        for (input, output) in pairs(&[
            (&format!("<add key=\"DbPassword\" xdt:Transform=\"Replace\" value=\"{b}\"/>"), "<add key=\"DbPassword\" xdt:Transform=\"Replace\" value=\"[REDACTED]\"/>"),
            (&format!("<add key=\"DbPassword\" xdt:Locator=\"Match(key)\" value=\"{b}\"/>"), "<add key=\"DbPassword\" xdt:Locator=\"Match(key)\" value=\"[REDACTED]\"/>"),
        ]) {
            assert_eq!(text_of(&input).0, output, "{input:?}");
        }
    }

    #[test]
    fn f_b11b_review_a_bare_key_name_s_arrow_value_goes() {
        // B1's fix (senior review, 2026-12-25): `=>` is one more separator
        // of `key-assignment`'s one branch, then a quoted value only, so no
        // quote or symbol is needed before the name: Perl's
        // `signing_key => '…'` goes too. A bare value after `=>` stays.
        let k = format!("{}9", made_up(164));
        for (input, output) in pairs(&[
            (&format!("my %c = (signing_key => '{k}');"), "my %c = (signing_key => '[REDACTED]');"),
            (&format!("'signing_key' => '{k}',"), "'signing_key' => '[REDACTED]',"),
            (&format!("{{ :hmac_key => \"{k}\" }}"), "{ :hmac_key => \"[REDACTED]\" }"),
            (&format!("'app_key' => 'base64:{k}',"), "'app_key' => 'base64:[REDACTED]',"),
        ]) {
            assert_eq!(text_of(&input), (output.to_string(), vec![("key-assignment", 1)]), "{input:?}");
        }
        let near = format!("signing_key => {k},");
        assert_eq!(text_of(&near), (near.clone(), vec![]));
    }

    #[test]
    fn f_b11b_review_a_form_field_s_label_stays() {
        // Minor 7 (senior review, 2026-12-25) named two over-redactions
        // that B2's fix also ends, as only a settings element's text is
        // read: a form field's label after a secret-named `<input>`, and a
        // .resx `<data>` value (pinned in the element-text test). Both come
        // back byte for byte, as on `main`.
        let near = "<label><input name=\"password\" type=\"password\"> Show password</label>";
        assert_eq!(text_of(near), (near.to_string(), vec![]));
    }

    /// Not a test. Standard base64 with padding (RFC 4648 section 4), so
    /// F-B11c's encoded keys and `auth` values are built at test time.
    fn f_b11c_base64(bytes: &[u8]) -> String {
        bytes
            .chunks(3)
            .flat_map(|chunk| {
                let n = chunk.iter().fold(0u32, |acc, b| (acc << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
                (0..4).map(move |i| if i <= chunk.len() { BASE64.as_bytes()[((n >> (18 - 6 * i)) & 63) as usize] as char } else { '=' })
            })
            .collect()
    }

    /// Not a test. A made-up PEM block: `label`, then `lines` lines of 64
    /// base64 characters.
    fn f_b11c_pem(label: &str, seed: u64, lines: usize) -> String {
        let g = Gen::new(seed);
        let body: Vec<String> = (0..lines).map(|_| g.text(BASE64, 64)).collect();
        format!("-----BEGIN {label}-----\n{}\n-----END {label}-----\n", body.join("\n"))
    }

    #[test]
    fn f_b11c_a_kubeconfig_s_client_key_data_goes() {
        // A kubeconfig's `client-key-data` is a client key's PEM text in
        // base64, for every label `pem-private-key` reads; the certificate
        // beside it stays.
        let cert = f_b11c_base64(f_b11c_pem("CERTIFICATE", 1201, 4).as_bytes());
        for label in ["RSA PRIVATE KEY", "EC PRIVATE KEY", "PRIVATE KEY", "ENCRYPTED PRIVATE KEY", "OPENSSH PRIVATE KEY", "DSA PRIVATE KEY", "PGP PRIVATE KEY BLOCK"] {
            let key = f_b11c_base64(f_b11c_pem(label, 1202, 6).as_bytes());
            let input = format!("users:\n- name: admin\n  user:\n    client-certificate-data: {cert}\n    client-key-data: {key}\n");
            let want = format!("users:\n- name: admin\n  user:\n    client-certificate-data: {cert}\n    client-key-data: [REDACTED]\n");
            assert_eq!(text_of(&input), (want, vec![("base64-private-key", 1)]), "{label}");
        }
    }

    #[test]
    fn f_b11c_a_secret_s_tls_key_goes_in_every_layout() {
        let cert = f_b11c_base64(f_b11c_pem("CERTIFICATE", 1211, 4).as_bytes());
        let key = f_b11c_base64(f_b11c_pem("PRIVATE KEY", 1212, 10).as_bytes());
        // `kubectl get secret -o yaml` and `-o json`, and a generic
        // Secret made from a key file (`--from-file=id_ed25519`).
        let ssh = f_b11c_base64(f_b11c_pem("OPENSSH PRIVATE KEY", 1213, 6).as_bytes());
        for (input, secret) in [
            (format!("apiVersion: v1\ndata:\n  tls.crt: {cert}\n  tls.key: {key}\nkind: Secret\ntype: kubernetes.io/tls\n"), &key),
            (format!("{{\n    \"data\": {{\n        \"tls.crt\": \"{cert}\",\n        \"tls.key\": \"{key}\"\n    }}\n}}"), &key),
            (format!("data:\n  id_ed25519: {ssh}\ntype: Opaque\n"), &ssh),
        ] {
            assert_eq!(text_of(&input), (input.replace(secret.as_str(), "[REDACTED]"), vec![("base64-private-key", 1)]), "{input:?}");
        }
        // Wrapped at 76 columns, as GNU base64 writes it: the whole run
        // goes, its last line too when it holds 16 or more characters.
        let lines: Vec<&str> = key.as_bytes().chunks(76).map(|line| std::str::from_utf8(line).expect("ascii")).collect();
        assert!(lines.len() > 3 && lines[lines.len() - 1].len() >= 16, "{}", lines[lines.len() - 1].len());
        let input = format!("$ base64 tls.key\n{}\n$ ls\n", lines.join("\n"));
        assert_eq!(text_of(&input), ("$ base64 tls.key\n[REDACTED]\n$ ls\n".to_string(), vec![("base64-private-key", 1)]));
    }

    #[test]
    fn f_b11c_a_sas_signature_goes_and_the_rest_of_the_url_stays() {
        // A SHA-256 HMAC in base64: 43 characters and `=`, here with a `+`
        // and a `/`, written URL-escaped or not.
        let g = Gen::new(1220);
        let raw = format!("{}+{}/=", g.text(BASE64, 20), g.text(BASE64, 21));
        let escaped = raw.replace('+', "%2B").replace('/', "%2F").replace('=', "%3D");
        for (before, sig, after) in [
            ("https://acct1.blob.core.windows.net/files/report.csv?sp=r&st=2026-12-27T01:00:00Z&se=2026-12-28T01:00:00Z&spr=https&sv=2022-11-02&sr=b&sig=", &escaped, ""),
            ("curl 'https://acct1.blob.core.windows.net/files?sv=2022-11-02&sig=", &escaped, "&se=2026-12-28T01%3A00%3A00Z&sp=rl&restype=container'"),
            ("SharedAccessSignature sr=https%3A%2F%2Fns1.servicebus.windows.net%2F&sig=", &raw, "&se=1798761600&skn=RootManageSharedAccessKey"),
            ("BlobEndpoint=https://acct1.blob.core.windows.net/;SharedAccessSignature=sv=2022-11-02&ss=b&srt=sco&sp=rl&se=2026-12-28T01:00:00Z&sig=", &escaped, ""),
        ] {
            let input = format!("{before}{sig}{after}");
            assert_eq!(text_of(&input), (format!("{before}[REDACTED]{after}"), vec![("azure-sas-signature", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_a_docker_config_auth_goes() {
        let auth = f_b11c_base64(format!("ci-bot:{}", made_up(1230)).as_bytes());
        // A password past ASCII still decodes to text with a `:`.
        let wide = f_b11c_base64("deploy:pässwörd-1230".as_bytes());
        for (input, secret) in [
            (format!("{{\"auths\":{{\"registry.example.test\":{{\"auth\":\"{auth}\"}}}}}}"), &auth),
            (format!("{{\n\t\"auths\": {{\n\t\t\"https://index.docker.io/v1/\": {{\n\t\t\t\"auth\": \"{auth}\"\n\t\t}}\n\t}}\n}}"), &auth),
            (format!("{{\\\"auths\\\":{{\\\"ghcr.io\\\":{{\\\"auth\\\":\\\"{auth}\\\"}}}}}}"), &auth),
            (format!("{{\"auths\": {{\"r.example.test\": {{\"auth\": \"{wide}\"}}}}}}"), &wide),
        ] {
            assert_eq!(text_of(&input), (input.replace(secret.as_str(), "[REDACTED]"), vec![("docker-config-auth", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_a_session_cookie_goes_and_its_name_stays() {
        let v = format!("{}7", made_up(1240));
        for name in ["sessionid", "PHPSESSID", "JSESSIONID", "ASP.NET_SessionId", "connect.sid", "laravel_session", "laravel-session", "_shop_session", "__Host-sessionid"] {
            for (before, after) in [("Cookie: theme=dark; ", "; lang=en"), ("Set-Cookie: ", "; Path=/; HttpOnly"), ("curl -b '", "' https://app.example.test/")] {
                let input = format!("{before}{name}={v}{after}");
                assert_eq!(text_of(&input), (format!("{before}{name}=[REDACTED]{after}"), vec![("session-cookie", 1)]), "{input:?}");
            }
        }
        // The Servlet URL parameter, and the values Rails and express-session
        // write (URL escapes, `--`, `.`).
        for (before, value, after) in [
            ("GET /shop/cart;jsessionid=", format!("{}0A1B", made_up(1241).to_uppercase()), "?page=2 HTTP/1.1"),
            ("Cookie: _shop_session=", format!("{}%3D%3D--0a1b2c3d4e5f", made_up(1242)), ""),
            ("Cookie: connect.sid=", format!("s%3A{}.{}", made_up(1243), made_up(1244)), "; theme=dark"),
        ] {
            let input = format!("{before}{value}{after}");
            assert_eq!(text_of(&input), (format!("{before}[REDACTED]{after}"), vec![("session-cookie", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_a_jwk_s_private_members_go_and_its_public_ones_stay() {
        let g = Gen::new(1250);
        let b = |n: usize| g.text(URLSAFE, n);
        let (x, y, d) = (b(43), b(43), b(43));
        // EC in RFC 7517 appendix A.2's member order; OKP as RFC 8037's
        // example lays it out; a symmetric key's `k`; inside a JSON string.
        for input in [
            format!("{{\"kty\":\"EC\",\"crv\":\"P-256\",\"x\":\"{x}\",\"y\":\"{y}\",\"d\":\"{d}\",\"use\":\"enc\",\"kid\":\"1\"}}"),
            format!("{{\"kty\":\"OKP\",\"crv\":\"Ed25519\",\n\"d\":\"{d}\",\n\"x\":\"{x}\"}}"),
            format!("{{\n  \"kty\": \"oct\",\n  \"k\": \"{d}\",\n  \"alg\": \"HS256\"\n}}"),
            format!("\"{{\\\"kty\\\":\\\"EC\\\",\\\"crv\\\":\\\"P-256\\\",\\\"d\\\":\\\"{d}\\\",\\\"x\\\":\\\"{x}\\\"}}\""),
        ] {
            assert_eq!(text_of(&input), (input.replace(&d, "[REDACTED]"), vec![("jwk-private-key", 1)]), "{input:?}");
        }
        // RSA: in the RFC's order the private members run from `d` to `qi`
        // and go as one secret; sorted by name (`jq -S`), `kty` falls
        // between them, so the members before it and those after it are two.
        let (n, rd, p, q, dp, dq, qi) = (b(86), b(86), b(43), b(43), b(43), b(43), b(43));
        let rfc = format!("{{\"kty\":\"RSA\",\"n\":\"{n}\",\"e\":\"AQAB\",\"d\":\"{rd}\",\"p\":\"{p}\",\"q\":\"{q}\",\"dp\":\"{dp}\",\"dq\":\"{dq}\",\"qi\":\"{qi}\",\"alg\":\"RS256\",\"kid\":\"2011-04-29\"}}");
        let want = format!("{{\"kty\":\"RSA\",\"n\":\"{n}\",\"e\":\"AQAB\",\"d\":\"[REDACTED]\",\"alg\":\"RS256\",\"kid\":\"2011-04-29\"}}");
        assert_eq!(text_of(&rfc), (want, vec![("jwk-private-key", 1)]));
        let sorted = format!("{{\"d\":\"{rd}\",\"dp\":\"{dp}\",\"dq\":\"{dq}\",\"e\":\"AQAB\",\"kty\":\"RSA\",\"n\":\"{n}\",\"p\":\"{p}\",\"q\":\"{q}\",\"qi\":\"{qi}\"}}");
        let want = format!("{{\"d\":\"[REDACTED]\",\"e\":\"AQAB\",\"kty\":\"RSA\",\"n\":\"{n}\",\"p\":\"[REDACTED]\"}}");
        assert_eq!(text_of(&sorted), (want, vec![("jwk-private-key", 2)]));
        // A key set of two private keys.
        let d2 = b(43);
        let set = format!("{{\"keys\":[{{\"kty\":\"EC\",\"d\":\"{d}\",\"x\":\"{x}\"}},{{\"kty\":\"OKP\",\"d\":\"{d2}\",\"x\":\"{y}\"}}]}}");
        let want = format!("{{\"keys\":[{{\"kty\":\"EC\",\"d\":\"[REDACTED]\",\"x\":\"{x}\"}},{{\"kty\":\"OKP\",\"d\":\"[REDACTED]\",\"x\":\"{y}\"}}]}}");
        assert_eq!(text_of(&set), (want, vec![("jwk-private-key", 2)]));
    }

    #[test]
    fn f_b11c_an_aws_secret_beside_its_id_goes() {
        let g = Gen::new(1260);
        let id = format!("AKIA{}", g.text(UPPER, 16));
        let secret = format!("{}/{}+{}", g.text(BASE64, 13), g.text(BASE64, 13), g.text(BASE64, 12));
        for (input, want) in [
            (format!("Access key ID,Secret access key\n{id},{secret}\n"), "Access key ID,Secret access key\n[REDACTED],[REDACTED]\n".to_string()),
            (
                format!("User name,Password,Access key ID,Secret access key,Console login link\nci-bot,,{id},{secret},https://123456789012.signin.aws.amazon.com/console"),
                "User name,Password,Access key ID,Secret access key,Console login link\nci-bot,,[REDACTED],[REDACTED],https://123456789012.signin.aws.amazon.com/console".to_string(),
            ),
            (format!("{id}\t{secret}"), "[REDACTED]\t[REDACTED]".to_string()),
            (format!("\"{id}\",\"{secret}\""), "\"[REDACTED]\",\"[REDACTED]\"".to_string()),
            (format!("| {id} | {secret} |"), "| [REDACTED] | [REDACTED] |".to_string()),
        ] {
            assert_eq!(text_of(&input), (want, vec![("aws-access-key-id", 1), ("aws-secret-access-key", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_an_odbc_password_goes() {
        let v = made_up(1270);
        for (input, want) in [
            (
                format!("Driver={{ODBC Driver 18 for SQL Server}};Server=tcp:db.example.test,1433;Database=app;Uid=sa;Pwd={v};Encrypt=yes;"),
                "Driver={ODBC Driver 18 for SQL Server};Server=tcp:db.example.test,1433;Database=app;Uid=sa;Pwd=[REDACTED];Encrypt=yes;".to_string(),
            ),
            (format!("DRIVER={{SQL Server}};SERVER=db1;UID=sa;PWD={{{v};x}}}}y}};APP=x"), "DRIVER={SQL Server};SERVER=db1;UID=sa;PWD=[REDACTED];APP=x".to_string()),
            (format!("dsn=reports; uid=app; pwd={v}"), "dsn=reports; uid=app; pwd=[REDACTED]".to_string()),
            (format!("pyodbc.connect(\"DSN=reports;UID=app;PWD={v}\")"), "pyodbc.connect(\"DSN=reports;UID=app;PWD=[REDACTED]\")".to_string()),
        ] {
            assert_eq!(text_of(&input), (want, vec![("odbc-password", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_a_secret_named_env_pair_goes_and_other_pairs_stay() {
        let v = made_up(1280);
        for (input, want) in [
            (
                format!("    env:\n    - name: DB_PASSWORD\n      value: {v}\n    - name: LOG_LEVEL\n      value: debug\n"),
                "    env:\n    - name: DB_PASSWORD\n      value: [REDACTED]\n    - name: LOG_LEVEL\n      value: debug\n".to_string(),
            ),
            (format!("- name: \"API_KEY\"\n  value: \"{v}\"\n"), "- name: \"API_KEY\"\n  value: \"[REDACTED]\"\n".to_string()),
            (format!("- name: github_token\n  value: '{v}'\n"), "- name: github_token\n  value: '[REDACTED]'\n".to_string()),
            (format!("\"env\":[{{\"name\":\"GITHUB_TOKEN\",\"value\":\"{v}\"}}]"), "\"env\":[{\"name\":\"GITHUB_TOKEN\",\"value\":\"[REDACTED]\"}]".to_string()),
            (
                format!("\"env\": [\n    {{\n        \"name\": \"DB_PASSWORD\",\n        \"value\": \"{v}\"\n    }}\n]"),
                "\"env\": [\n    {\n        \"name\": \"DB_PASSWORD\",\n        \"value\": \"[REDACTED]\"\n    }\n]".to_string(),
            ),
            (format!("\"environment\": [{{\"name\": \"API_SECRET\", \"value\": \"{v}\"}}, {{\"name\": \"REGION\", \"value\": \"eu-west-1\"}}]"), "\"environment\": [{\"name\": \"API_SECRET\", \"value\": \"[REDACTED]\"}, {\"name\": \"REGION\", \"value\": \"eu-west-1\"}]".to_string()),
            (format!("{{\\\"name\\\":\\\"DB_PASSWORD\\\",\\\"value\\\":\\\"{v}\\\"}}"), "{\\\"name\\\":\\\"DB_PASSWORD\\\",\\\"value\\\":\\\"[REDACTED]\\\"}".to_string()),
        ] {
            assert_eq!(text_of(&input), (want, vec![("name-value-secret", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_near_misses_come_back_byte_for_byte() {
        // The costs F-B11c's rules must not pay: each comes back as it
        // went in, with nothing counted, before the rules and after.
        let g = Gen::new(1290);
        let v = made_up(1291);
        let cert = f_b11c_base64(f_b11c_pem("CERTIFICATE", 1292, 4).as_bytes());
        let public = f_b11c_base64(f_b11c_pem("PUBLIC KEY", 1293, 3).as_bytes());
        let request = f_b11c_base64(f_b11c_pem("CERTIFICATE REQUEST", 1294, 3).as_bytes());
        let config = f_b11c_base64(b"{\"listen\": \"0.0.0.0:8080\", \"workers\": 4, \"log\": \"info\"}");
        let auth_none = f_b11c_base64(b"foobar-no-colon");
        let hex40 = g.text(LOWER_HEX, 40);
        let b40 = g.text(BASE64, 40);
        let near = [
            // Base64 that is not a private key: a certificate, a public
            // key, a certificate request, a config file.
            format!("client-certificate-data: {cert}\ncertificate-authority-data: {cert}"),
            format!("tls.crt: {cert}\npublic.pem: {public}\ncsr: {request}"),
            format!("data:\n  config.json: {config}\n"),
            // `sig=` that is not a SHA-256 HMAC in base64: short, hex, 43
            // characters with no `=`, and other names.
            "https://example.test/img?sig=abc123&w=200".to_string(),
            format!("https://cdn.example.test/a.png?sig={}", g.text(LOWER_HEX, 64)),
            format!("https://cdn.example.test/a.png?sig={}&x=1", g.text(ALNUM, 43)),
            format!("https://bucket.example.test/o?X-Amz-Signature={}", g.text(LOWER_HEX, 64)),
            format!("signature={}=", g.text(BASE64, 43)),
            // `auth` that is not base64 of `user:password`.
            format!("{{\"auth\": \"none\", \"a\": {{\"auth\": \"true\"}}, \"b\": {{\"auth\": \"basic\"}}, \"c\": {{\"auth\": \"oauth2\"}}, \"d\": {{\"auth\": \"{auth_none}\"}}}}"),
            "auth: required\nauth_type: \"jwt\"".to_string(),
            // A cookie with no session-like name; a session name with no
            // digit in its value (code); a framework setting.
            "Cookie: theme=dark; lang=en-GB; consent=accepted-all-2026".to_string(),
            format!("Cookie: session={v}; sid={v}; session_id={v}"),
            "client.get(url, cookies={\"x\": 1}); sessionid=request.session.session_key".to_string(),
            "SESSION_COOKIE_NAME = \"sessionid\"\nini_set('session.name', 'PHPSESSID');".to_string(),
            // `"d"` outside a JWK, a public JWK, and a short `"d"`.
            format!("{{\"type\":\"point\",\"d\":\"{}\",\"x\":1}}", g.text(URLSAFE, 43)),
            format!("{{\"kty\":\"EC\",\"crv\":\"P-256\",\"x\":\"{}\",\"y\":\"{}\"}}", g.text(URLSAFE, 43), g.text(URLSAFE, 43)),
            format!("{{\"kty\":\"RSA\",\"n\":\"{}\",\"e\":\"AQAB\",\"alg\":\"RS256\"}}", g.text(URLSAFE, 86)),
            "{\"kty\":\"EC\",\"d\":\"short-value\"}".to_string(),
            format!("{{\"d\": \"2026-12-27\", \"p\": \"{}\", \"q\": \"{}\"}}", g.text(URLSAFE, 20), g.text(URLSAFE, 20)),
            // A 40-character column with no access key id beside it.
            format!("id,checksum\n1,{hex40}\n2,{b40}\n"),
            format!("name,token\nci,{b40}\n"),
            // `value` under names that hold no secret, and a secret name
            // whose value comes from elsewhere.
            "env:\n- name: LOG_LEVEL\n  value: debug\n- name: frontend\n  value: web\n".to_string(),
            "- name: DB_PASSWORD\n  valueFrom:\n    secretKeyRef:\n      name: db\n      key: password\n".to_string(),
            "- name: DB_PASSWORD\n  value: $(DB_PASS_FROM_SECRET)\n".to_string(),
            "[{\"name\": \"LOG_LEVEL\", \"value\": \"debug\"}, {\"name\": \"REGION\", \"value\": \"eu-west-1\"}]".to_string(),
            // A shell's `PWD`, and `PWD=` with no `;` before it.
            "cd /srv; PWD=/srv ls; export PWD=$HOME; x;PWD=~deploy/a".to_string(),
            "PWD=/home/app\nOLDPWD=/home".to_string(),
        ];
        for input in near {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_an_access_key_id_with_no_secret_after_it_keeps_the_rest() {
        // The id goes as on `main` (`aws-access-key-id`); a run after it
        // that is not 40 characters of the secret's alphabet stays.
        let g = Gen::new(1295);
        let id = format!("AKIA{}", g.text(UPPER, 16));
        for tail in [g.text(BASE64, 41), g.text(BASE64, 39), format!("{}=", g.text(BASE64, 40)), "us-east-1".to_string()] {
            let input = format!("{id},{tail}\n");
            assert_eq!(text_of(&input), (format!("[REDACTED],{tail}\n"), vec![("aws-access-key-id", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_an_azure_account_key_was_already_taken_and_its_limits_stay() {
        // An Azure Storage connection string's `AccountKey` (Azure's
        // "Configure a connection string" page, read live 2026-12-27) is
        // taken by `key-assignment` since F-B11b, its camel-case `…Key`
        // list; a Service Bus `SharedAccessKey` by `secret-assignment`.
        // F-B11c adds no rule for them.
        let key = format!("{}{}==", made_up(1296), Gen::new(1297).text(BASE64, 70));
        let input = format!("DefaultEndpointsProtocol=https;AccountName=acct1;AccountKey={key};EndpointSuffix=core.windows.net");
        assert_eq!(
            text_of(&input),
            ("DefaultEndpointsProtocol=https;AccountName=acct1;AccountKey=[REDACTED];EndpointSuffix=core.windows.net".to_string(), vec![("key-assignment", 1)])
        );
        let input = format!("Endpoint=sb://ns1.servicebus.windows.net/;SharedAccessKeyName=reader;SharedAccessKey={key}");
        assert_eq!(text_of(&input).1, vec![("secret-assignment", 2)]);
        assert!(leaks(&text_of(&input).0, &key).is_none());
        // Stated limits, pinned so a change shows: the name in lower case,
        // a JWK written as a JavaScript object, a pair with `value` before
        // `name`, and a Docker config Secret's `.dockerconfigjson` (the
        // whole file in base64, so its `auth` is base64 twice).
        let d = Gen::new(1298).text(URLSAFE, 43);
        let docker = f_b11c_base64(format!("{{\"auths\":{{\"r.example.test\":{{\"auth\":\"{}\"}}}}}}", f_b11c_base64(b"ci:pw-1298")).as_bytes());
        for input in [
            format!("accountkey={key}"),
            format!("const jwk = {{ kty: 'EC', crv: 'P-256', d: '{d}' }};"),
            format!("- value: {d}\n  name: DB_PASSWORD\n"),
            format!("data:\n  .dockerconfigjson: {docker}\n"),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    /// Not a test. F-B11c's rule ids, in `RULES`' order.
    const F_B11C: [&str; 8] = [
        "base64-private-key", "azure-sas-signature", "docker-config-auth", "session-cookie", "jwk-private-key",
        "aws-secret-access-key", "odbc-password", "name-value-secret",
    ];

    #[test]
    fn f_b11c_starting_at_the_secret_finds_what_starting_before_it_finds() {
        // The property `redact`'s search loop relies on (F-51.3b), for the
        // eight F-B11c rules: a match that starts before a secret finds the
        // same secret or none. Glued layouts of their fakes, with and
        // without the term, give the same text and counts. Each fake's
        // value passes the checks `redact_with` runs (a cookie's digit, a
        // Docker `auth` of `user:password`), which the loop without the
        // term does not run.
        let rules = compile(RULES).expect("the rules compile");
        let glue = ["", "", " ", "\t", "\n", "x", "_", ":", "=", ";", ",", "'", "\"", "-", "é", "\\\"", "{", "}", "|"];
        let mut changed = 0;
        for seed in 0..3000u64 {
            let g = Gen::new(seed + 14_000);
            let mut input = String::new();
            for _ in 0..2 + g.below(4) {
                input.push_str(glue[g.below(glue.len())]);
                input.push_str(&fake(F_B11C[g.below(F_B11C.len())], &g).0);
            }
            let (text, counts) = text_of(&input);
            if text != input {
                changed += 1;
            }
            assert_eq!((text, counts), redact_without_the_term(&input, &rules), "seed {seed}: {input:?}");
        }
        assert!(changed >= 2900, "{changed}");
    }

    #[test]
    fn f_b11c_a_value_between_two_of_the_same_shape_is_not_hidden() {
        // F-B11a's lesson, for F-B11c's rules: two values of each new rule
        // on one text, with a value of another listed rule between them,
        // glued in turn by nothing, a space and a line break: none of the
        // three may survive.
        for rule in F_B11C {
            for seed in 0..60u64 {
                let g = Gen::new(seed * 37 + 1400);
                let (first, first_secret) = fake(rule, &g);
                let (second, second_secret) = fake(rule, &g);
                let other = EXPECTED[g.below(EXPECTED.len())];
                let (middle, middle_secret) = fake(other, &g);
                let glue = ["", " ", "\n"][g.below(3)];
                let input = format!("{first}{glue}{middle}{glue}{second}");
                let out = text_of(&input).0;
                for secret in [&first_secret, &middle_secret, &second_secret] {
                    assert!(leaks(&out, secret).is_none(), "{rule} seed {seed} ({other}): {input:?} -> {out:?}");
                }
            }
        }
    }

    #[test]
    fn f_b11c_a_wrapped_key_s_short_last_line_stays() {
        // A key wrapped at 76 columns whose last line is shorter than 16
        // characters keeps that line: it lies inside the base64 of the END
        // line (25 bytes or more), so it holds none of the key.
        let wrapped = f_b11c_base64(f_b11c_pem("PRIVATE KEY", 1299, 8).as_bytes());
        let lines: Vec<&str> = wrapped.as_bytes().chunks(76).map(|line| std::str::from_utf8(line).expect("ascii")).collect();
        let last = lines[lines.len() - 1];
        assert!(last.len() < 16, "{}", last.len());
        assert_eq!(text_of(&format!("{}\n", lines.join("\n"))), (format!("[REDACTED]\n{last}\n"), vec![("base64-private-key", 1)]));
    }

    #[test]
    fn f_b11c_a_pwd_with_a_space_after_its_equals_sign_stays() {
        // Found by the corpus run over this repository: prose that names
        // the shell's `PWD=` after a `;` lost the rest of its sentence.
        // ODBC writes `attribute-keyword=attribute-value` with nothing
        // after `=`, so a value that starts with a space is not taken.
        for input in [
            "MYSQL_PWD of the _PWD names (DB_PWD= keeps its value; PWD= is the working folder and stays)",
            "Server=db1;Uid=sa; Pwd = see the vault entry",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_attack_a_base64_key_after_other_text_goes_at_every_offset() {
        // Attack round A1: the base64 of `-----BEGIN ` was read only when the
        // BEGIN line starts at a byte offset divisible by 3. `openssl ecparam
        // -genkey` writes 71 bytes of EC PARAMETERS first (secp384r1), a key
        // file may start with a line break, and a bundle puts a certificate
        // first. The text before the key, and the one or two base64
        // characters that mix its last byte with the key's first, stay; the
        // key from its BEGIN line on goes.
        let key = f_b11c_pem("EC PRIVATE KEY", 1401, 3);
        let params = "-----BEGIN EC PARAMETERS-----\nBgUrgQQAIg==\n-----END EC PARAMETERS-----\n";
        assert_eq!(params.len(), 71);
        let mut prefixes = vec![params.to_string(), "\n".to_string(), f_b11c_pem("CERTIFICATE", 1402, 3)];
        prefixes.extend((0..6).map(|n| "x".repeat(n)));
        for prefix in prefixes {
            let encoded = f_b11c_base64(format!("{prefix}{key}").as_bytes());
            let cut = (prefix.len() * 4).div_ceil(3);
            let want = (format!("  tls.key: {}[REDACTED]\n", &encoded[..cut]), vec![("base64-private-key", 1)]);
            assert_eq!(text_of(&format!("  tls.key: {encoded}\n")), want, "{prefix:?}");
        }
    }

    #[test]
    fn f_b11c_attack_a_json_key_login_goes_and_other_control_bytes_stay() {
        // Attack round A2: a Google Artifact Registry login with the user
        // `_json_key` has the key file, line breaks and all, as its password.
        // Decoded text with a line break or a tab still counts; decoded text
        // with another control byte is still not a user and password.
        let g = Gen::new(1410);
        let body = g.text(BASE64, 64);
        for (project, end, indent) in [("fake-proj", "\n", "  "), ("fake-projx", "\n", "  "), ("fake-projxx", "\n", "  "), ("fake-proj", "\r\n", "\t")] {
            let json = format!(
                "{{{end}{indent}\"type\": \"service_account\",{end}{indent}\"project_id\": \"{project}\",{end}{indent}\"private_key\": \"-----BEGIN PRIVATE KEY-----\\n{body}\\n-----END PRIVATE KEY-----\\n\",{end}{indent}\"client_email\": \"ci@{project}.iam.gserviceaccount.com\"{end}}}{end}"
            );
            let auth = f_b11c_base64(format!("_json_key:{json}").as_bytes());
            let (out, counts) = text_of(&format!("{{\"auths\": {{\"us-docker.pkg.dev\": {{\"auth\": \"{auth}\"}}}}}}"));
            assert_eq!(out, "{\"auths\": {\"us-docker.pkg.dev\": {\"auth\": \"[REDACTED]\"}}}", "{project} {end:?}");
            assert!(counts.contains(&("docker-config-auth", 1)), "{counts:?}");
        }
        let bell = format!("{{\"auth\": \"{}\"}}", f_b11c_base64(b"ab:\x07cdefgh"));
        assert_eq!(text_of(&bell), (bell.clone(), vec![]));
    }

    #[test]
    fn f_b11c_attack_an_aws_secret_in_the_cli_s_text_output_goes() {
        // Attack round A3: the AWS CLI's `--output text` sorts each object's
        // members by name, so `iam create-access-key` writes the id, then
        // `CreateDate`, then the secret, and `sts assume-role` the id, then
        // `Expiration`, then the secret; s3fs's password file joins the two
        // with `:`. The session token after an `sts` secret is not taken.
        let g = Gen::new(1420);
        let id = format!("AKIA{}", g.text(UPPER, 16));
        let temporary = format!("ASIA{}", g.text(UPPER, 16));
        let secret = format!("{}/{}+{}", g.text(BASE64, 13), g.text(BASE64, 13), g.text(BASE64, 12));
        let token = g.text(ALNUM, 120);
        for (input, want) in [
            (format!("ACCESSKEY\t{id}\t2026-12-27T10:00:00+00:00\t{secret}\tActive\tci-bot\n"), "ACCESSKEY\t[REDACTED]\t2026-12-27T10:00:00+00:00\t[REDACTED]\tActive\tci-bot\n".to_string()),
            (format!("ACCESSKEY\t{id}\t2015-03-09T18:39:23.411Z\t{secret}\tActive\tci-bot"), "ACCESSKEY\t[REDACTED]\t2015-03-09T18:39:23.411Z\t[REDACTED]\tActive\tci-bot".to_string()),
            (format!("CREDENTIALS\t{temporary}\t2026-12-27T11:00:00Z\t{secret}\t{token}\n"), format!("CREDENTIALS\t[REDACTED]\t2026-12-27T11:00:00Z\t[REDACTED]\t{token}\n")),
            (format!("{id}   2026-12-27T10:00:00+00:00   {secret}"), "[REDACTED]   2026-12-27T10:00:00+00:00   [REDACTED]".to_string()),
            (format!("echo {id}:{secret} > passwd-s3fs"), "echo [REDACTED]:[REDACTED] > passwd-s3fs".to_string()),
        ] {
            let (out, counts) = text_of(&input);
            assert_eq!(out, want, "{input:?}");
            assert!(counts.contains(&("aws-secret-access-key", 1)), "{counts:?}");
        }
    }

    #[test]
    fn f_b11c_attack_a_sas_signature_after_an_escaped_ampersand_goes() {
        // Attack round A4: Go's JSON encoder writes `&` as `\u0026` (kubectl,
        // Terraform state), so no word edge comes before `sig`.
        let g = Gen::new(1430);
        let sig = format!("{}%2B{}%3D", g.text(ALNUM, 21), g.text(ALNUM, 21));
        for (input, want) in [
            (format!(r#""sas": "?sv=2022-11-02\u0026ss=b\u0026srt=sco\u0026sp=rl\u0026sig={sig}""#), r#""sas": "?sv=2022-11-02\u0026ss=b\u0026srt=sco\u0026sp=rl\u0026sig=[REDACTED]""#.to_string()),
            (format!(r#"{{\"url\": \"https://acct1.blob.core.windows.net/c/a.vhd?sv=2022-11-02\\u0026sr=b\\u0026sig={sig}\"}}"#), r#"{\"url\": \"https://acct1.blob.core.windows.net/c/a.vhd?sv=2022-11-02\\u0026sr=b\\u0026sig=[REDACTED]\"}"#.to_string()),
        ] {
            assert_eq!(text_of(&input), (want, vec![("azure-sas-signature", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_attack_asp_net_core_and_codeigniter_session_cookies_go() {
        // Attack round A5: ASP.NET Core's session cookie and its cookie
        // authentication cookie (split into `C1`, `C2`, … when long) and
        // CodeIgniter's session cookie. The name stays; another
        // `.AspNetCore.` cookie (the culture setting) stays.
        let v = format!("CfDJ8{}", made_up(1440));
        for (input, want) in [
            (format!("Cookie: .AspNetCore.Session={v}; theme=dark"), "Cookie: .AspNetCore.Session=[REDACTED]; theme=dark".to_string()),
            (format!("set-cookie: .AspNetCore.Cookies={v}; path=/; samesite=lax; httponly"), "set-cookie: .AspNetCore.Cookies=[REDACTED]; path=/; samesite=lax; httponly".to_string()),
            (format!("Cookie: .AspNetCore.CookiesC1={v}"), "Cookie: .AspNetCore.CookiesC1=[REDACTED]".to_string()),
            (format!("Cookie: ci_session={v}"), "Cookie: ci_session=[REDACTED]".to_string()),
        ] {
            assert_eq!(text_of(&input), (want, vec![("session-cookie", 1)]), "{input:?}");
        }
        let culture = "Cookie: .AspNetCore.Culture=c%3Den-US%7Cuic%3Den-US2";
        assert_eq!(text_of(culture), (culture.to_string(), vec![]));
    }

    /// Not a test. What `base64-private-key` leaves of `prefix` and a key
    /// after it, written in base64 and wrapped at `width` columns: the lines
    /// before the key's BEGIN line, and the base64 characters before the
    /// first one that mixes the prefix's last byte with the key's first,
    /// stay; the rest of the run goes, but a last line of fewer than 16
    /// characters, which lies inside the base64 of the END line.
    fn f_b11c_wrapped(prefix: &str, key: &str, width: usize) -> (String, String) {
        let encoded = f_b11c_base64(format!("{prefix}{key}").as_bytes());
        let lines: Vec<&str> = encoded.as_bytes().chunks(width).map(|line| std::str::from_utf8(line).expect("ascii")).collect();
        let cut = (prefix.len() * 4).div_ceil(3);
        let mut want = String::new();
        for line in &lines[..cut / width] {
            want.push_str(line);
            want.push('\n');
        }
        want.push_str(&lines[cut / width][..cut % width]);
        want.push_str("[REDACTED]\n");
        let last = lines[lines.len() - 1];
        if last.trim_end_matches('=').len() < 16 {
            want.push_str(last);
            want.push('\n');
        }
        (format!("{}\n", lines.join("\n")), want)
    }

    #[test]
    fn f_b11c_review_a_wrapped_key_goes_wherever_a_line_break_falls() {
        // Senior review B1: GNU `base64` wraps at 76 columns and `openssl
        // base64` at 64, so after text of some lengths a line break falls
        // inside the base64 of `-----BEGIN … PRIVATE KEY`, and the whole key
        // was stored. Every length from 0 to 119 bytes puts the break at
        // every place in that span at both widths.
        for label in ["EC PRIVATE KEY", "PRIVATE KEY", "ENCRYPTED PRIVATE KEY"] {
            let key = f_b11c_pem(label, 1501, 3);
            for width in [64, 76] {
                for n in 0..120 {
                    let (input, want) = f_b11c_wrapped(&"x".repeat(n), &key, width);
                    assert_eq!(text_of(&input), (want, vec![("base64-private-key", 1)]), "{label} {width} {n}");
                }
            }
        }
    }

    #[test]
    fn f_b11c_review_wrapped_key_files_from_openssl_go() {
        // Senior review B1's files: `openssl ecparam -genkey -name
        // prime256v1` output (75 bytes of EC PARAMETERS first) and a
        // certificate then its key, each through `openssl base64` (64
        // columns), and `openssl pkcs12 -nodes` output (Bag Attributes
        // first) through GNU `base64` (76 columns). The certificate stays.
        let params = "-----BEGIN EC PARAMETERS-----\nBggqhkjOPQMBBw==\n-----END EC PARAMETERS-----\n";
        assert_eq!(params.len(), 75);
        let bag = "Bag Attributes\n    friendlyName: api.example.test\n    localKeyId: 3A 7F 01 C2 5D 9E 44 B8 10 6A 2F 93 E7 0B 58 CD 21 F4 8A 66 \nKey Attributes: <No Attributes>\n";
        for (prefix, key, width) in [
            (params.to_string(), f_b11c_pem("EC PRIVATE KEY", 1511, 3), 64),
            (f_b11c_pem("CERTIFICATE", 1512, 10), f_b11c_pem("PRIVATE KEY", 1513, 26), 64),
            (bag.to_string(), f_b11c_pem("PRIVATE KEY", 1514, 26), 76),
        ] {
            let (input, want) = f_b11c_wrapped(&prefix, &key, width);
            // The base64 of `-----BEGIN … KEY` runs over a line break.
            let (cut, end) = ((prefix.len() * 4).div_ceil(3), ((prefix.len() + key.find(" KEY").expect("label") + 4) * 4).div_ceil(3));
            assert_ne!(cut / width, (end - 1) / width, "{prefix:?}");
            assert_eq!(text_of(&input), (want, vec![("base64-private-key", 1)]), "{prefix:?}");
        }
    }

    #[test]
    fn f_b11c_review_an_aws_secret_after_an_sso_expiration_goes() {
        // Senior review m1: `aws sso get-role-credentials --output text`
        // sorts `roleCredentials` by name (`accessKeyId`, `expiration`,
        // `secretAccessKey`, `sessionToken`), and `expiration` is a Long of
        // milliseconds since 1970.
        let g = Gen::new(1520);
        let temporary = format!("ASIA{}", g.text(UPPER, 16));
        let secret = format!("{}/{}+{}", g.text(BASE64, 13), g.text(BASE64, 13), g.text(BASE64, 12));
        let token = g.text(ALNUM, 120);
        let input = format!("ROLECREDENTIALS\t{temporary}\t1798761600000\t{secret}\t{token}\n");
        let (out, counts) = text_of(&input);
        assert_eq!(out, format!("ROLECREDENTIALS\t[REDACTED]\t1798761600000\t[REDACTED]\t{token}\n"));
        assert!(counts.contains(&("aws-secret-access-key", 1)), "{counts:?}");
    }

    #[test]
    fn f_b11c_review_a_session_name_given_a_call_stays() {
        // Senior review m3: the Rails branch's `_…_session=` took Python
        // code. A value a `(` follows is a call, not a cookie's value.
        for input in [
            "_aws_session=boto3.session.Session(profile_name=\"dev\")",
            "sessionid=make_session_2024(request)",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
        let input = "Cookie: _shop_session=Zq7Xw3Kp9Lm2Nb5Vc8Tr4Ys1; path=/";
        assert_eq!(text_of(input), ("Cookie: _shop_session=[REDACTED]; path=/".to_string(), vec![("session-cookie", 1)]));
    }

    #[test]
    fn f_b11c_review_a_wrapped_certificate_or_public_key_stays_at_every_offset() {
        // Near misses for B1: the base64 of a certificate or a public key
        // after other text, wrapped at 64 or 76 columns, and wrapped base64
        // whose line ends with part of the base64 of `-----BEGIN ` that the
        // next line does not go on with, stay as they are.
        for label in ["CERTIFICATE", "PUBLIC KEY", "RSA PUBLIC KEY"] {
            let block = f_b11c_pem(label, 1531, 3);
            for width in [64, 76] {
                for n in 0..120 {
                    let encoded = f_b11c_base64(format!("{}{block}", "x".repeat(n)).as_bytes());
                    let lines: Vec<&str> = encoded.as_bytes().chunks(width).map(|line| std::str::from_utf8(line).expect("ascii")).collect();
                    let input = format!("{}\n", lines.join("\n"));
                    assert_eq!(text_of(&input), (input.clone(), vec![]), "{label} {width} {n}");
                }
            }
        }
        let g = Gen::new(1532);
        let lines: Vec<String> = (0..6).map(|_| format!("{}LS0tLS1CRUdJ", g.text(ALNUM, 64))).collect();
        let input = format!("{}\n{}\n", lines.join("\n"), g.text(ALNUM, 76));
        assert_eq!(text_of(&input), (input.clone(), vec![]));
    }

    #[test]
    fn f_b11c_review_a_docker_auth_with_plus_and_slash_goes() {
        // Senior review m5: an `auth` value whose base64 holds both `+` and
        // `/`, so each of those two decoding arms has a test.
        let auth = f_b11c_base64(b"ci-bot:???>>>~~~");
        assert!(auth.contains('+') && auth.contains('/'), "{auth}");
        let input = format!("{{\"auths\":{{\"r.example.test\":{{\"auth\":\"{auth}\"}}}}}}");
        assert_eq!(text_of(&input), ("{\"auths\":{\"r.example.test\":{\"auth\":\"[REDACTED]\"}}}".to_string(), vec![("docker-config-auth", 1)]));
    }

    #[test]
    fn f_b11c_review_a_wrapped_key_behind_a_line_prefix_or_in_short_lines_is_missed() {
        // Named limits of B1's fix, pinned so a change to them is seen: a
        // wrapped key whose BEGIN line's base64 runs over a line break is
        // kept whole when every line starts with something other than
        // spaces or tabs (a diff's `+`, `cat -n`'s number), when the lines
        // hold fewer than 16 characters, and when the breaks are written
        // as `\n` inside one quoted string.
        let key = f_b11c_pem("EC PRIVATE KEY", 1541, 3);
        let encoded = f_b11c_base64(format!("{}{key}", "x".repeat(24)).as_bytes());
        let lines = |width: usize| -> Vec<&str> { encoded.as_bytes().chunks(width).map(|line| std::str::from_utf8(line).expect("ascii")).collect() };
        let diff: Vec<String> = lines(64).iter().map(|line| format!("+{line}")).collect();
        let numbered: Vec<String> = lines(64).iter().enumerate().map(|(i, line)| format!("{:>6}\t{line}", i + 1)).collect();
        for input in [
            format!("{}\n", diff.join("\n")),
            format!("{}\n", numbered.join("\n")),
            format!("{}\n", lines(12).join("\n")),
            format!("\"{}\\n\"", lines(64).join("\\n")),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11c_review_a_crlf_or_indented_wrapped_key_goes_wherever_a_line_break_falls() {
        // Senior review round 2, m7: B1's copy leaves out the `\r` before a
        // joined line break and the spaces or tabs after it, and no test
        // wrapped base64 that way. The round-1 sweep again, with CRLF line
        // ends and with every line indented (as under a YAML `tls.key: |`):
        // the indent and line end before the key stay, the key goes.
        let key = f_b11c_pem("EC PRIVATE KEY", 1601, 3);
        for (eol, indent) in [("\r\n", ""), ("\n", "    "), ("\n", "\t"), ("\r\n", "  ")] {
            for width in [64, 76] {
                for n in 0..120 {
                    let encoded = f_b11c_base64(format!("{}{key}", "x".repeat(n)).as_bytes());
                    let lines: Vec<&str> = encoded.as_bytes().chunks(width).map(|line| std::str::from_utf8(line).expect("ascii")).collect();
                    let cut = (n * 4).div_ceil(3);
                    let mut want: String = lines[..cut / width].iter().map(|line| format!("{indent}{line}{eol}")).collect();
                    want.push_str(&format!("{indent}{}[REDACTED]{eol}", &lines[cut / width][..cut % width]));
                    let last = lines[lines.len() - 1];
                    if last.trim_end_matches('=').len() < 16 {
                        want.push_str(&format!("{indent}{last}{eol}"));
                    }
                    let input: String = lines.iter().map(|line| format!("{indent}{line}{eol}")).collect();
                    assert_eq!(text_of(&input), (want, vec![("base64-private-key", 1)]), "{eol:?} {indent:?} {width} {n}");
                }
            }
        }
    }

    /// Not a test. A made-up Atlassian API token (F-B11d): `ATATT3x`,
    /// `header`, `body` base64url characters, then `=` and 8 capital hex
    /// digits when `suffix` is set.
    fn f_b11d_atlassian(g: &Gen, header: &str, body: usize, suffix: bool) -> String {
        let tail = if suffix { format!("={}", g.text("0123456789ABCDEF", 8)) } else { String::new() };
        format!("ATATT3x{header}{}{tail}", g.text(URLSAFE, body))
    }

    #[test]
    fn f_b11d_an_atlassian_api_token_goes_and_the_text_around_it_stays() {
        // Bug F-B11d: an Atlassian API token, as users report it (the header
        // `ATATT3xFfGF0`, 171 base64url characters, `=` and 8 capital hex
        // digits; Atlassian calls the length varied), goes whole wherever it
        // stands and is counted as `atlassian-api-token`: with and without
        // the `=` part, at the rule's shortest (20 characters after
        // `ATATT3x`), longer, and with another header after `ATATT3x`.
        let g = Gen::new(1501);
        for (header, body, suffix) in [("FfGF0", 171, true), ("FfGF0", 171, false), ("FfGF0", 15, false), ("FfGF0", 300, true), ("Q7zK2", 171, true), ("", 20, false)] {
            let t = f_b11d_atlassian(&g, header, body, suffix);
            assert_eq!(text_of(&format!("token {t} end")), ("token [REDACTED] end".to_string(), vec![("atlassian-api-token", 1)]), "{t}");
            for input in contexts(&t).into_iter().chain([
                format!("jira --server https://team.example.test --token {t}"),
                format!("{{\"email\": \"dev@example.test\", \"api_token\": \"{t}\"}}"),
                format!("export JIRA_API_TOKEN={t}"),
                format!("curl -u dev@example.test:{t} https://team.example.test/rest/api/3/myself"),
                format!("https://team.example.test/x?t={t}&y=1"),
            ]) {
                let (out, counts) = text_of(&input);
                assert!(leaks(&out, &t).is_none(), "{input:?} -> {out:?}");
                assert!(counts.iter().any(|(id, n)| *id == "atlassian-api-token" && *n == 1), "{input:?}: {counts:?}");
            }
        }
    }

    #[test]
    fn f_b11d_a_legacy_openai_key_goes_and_the_text_around_it_stays() {
        // Bug F-B11d: a legacy OpenAI user key, `sk-` with `T3BlbkFJ` (the
        // base64 of `OpenAI`) inside, goes whole wherever it stands and is
        // counted as `openai-key`: the 20 + 20 form users report, the shape
        // of OpenAI's own test with a `-` before the marker, a `sk-None-`
        // user key, and longer runs on either side.
        let g = Gen::new(1502);
        let keys = [
            format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 20)),
            format!("sk-{}-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 19), g.text(ALNUM, 20)),
            format!("sk-None-{}T3BlbkFJ{}", g.text(URLSAFE, 40), g.text(URLSAFE, 40)),
            format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 42), g.text(ALNUM, 42)),
        ];
        for k in &keys {
            assert_eq!(text_of(&format!("key {k} end")), ("key [REDACTED] end".to_string(), vec![("openai-key", 1)]), "{k}");
            for input in contexts(k).into_iter().chain([
                format!("OPENAI_API_KEY={k} python app.py"),
                format!("client = OpenAI(api_key=\"{k}\")"),
                format!("curl https://api.openai.com/v1/models -H \"Authorization: Bearer {k}\""),
                format!("openai.api_key = '{k}'"),
            ]) {
                let (out, counts) = text_of(&input);
                assert!(leaks(&out, k).is_none(), "{input:?} -> {out:?}");
                assert!(counts.iter().any(|(id, n)| *id == "openai-key" && *n == 1), "{input:?}: {counts:?}");
            }
        }
    }

    #[test]
    fn f_b11d_a_value_between_two_of_the_same_shape_is_not_hidden() {
        // F-B11a's lesson, for F-B11d's rule and branch: two values of each
        // on one text, with a value of another listed rule between them,
        // glued by nothing, a space or a line break: none of the three may
        // survive.
        let legacy = |g: &Gen| {
            let k = format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 20));
            (k.clone(), k)
        };
        for shape in ["atlassian-api-token", "openai-key legacy"] {
            for seed in 0..60u64 {
                let g = Gen::new(seed * 41 + 1505);
                let one = |g: &Gen| if shape == "openai-key legacy" { legacy(g) } else { fake(shape, g) };
                let (first, first_secret) = one(&g);
                let (second, second_secret) = one(&g);
                let other = EXPECTED[g.below(EXPECTED.len())];
                let (middle, middle_secret) = fake(other, &g);
                let glue = ["", " ", "\n"][g.below(3)];
                let input = format!("{first}{glue}{middle}{glue}{second}");
                let out = text_of(&input).0;
                for secret in [&first_secret, &middle_secret, &second_secret] {
                    assert!(leaks(&out, secret).is_none(), "{shape} seed {seed} ({other}): {input:?} -> {out:?}");
                }
            }
        }
    }

    #[test]
    fn f_b11d_near_misses_come_back_byte_for_byte() {
        // The costs F-B11d's rule and branch must not pay: each comes back as
        // it went in, with nothing counted, before them and after.
        let g = Gen::new(1503);
        let near = [
            // Atlassian: the header alone or cut short in a document, one
            // character short of the rule's 20 after `ATATT3x`, another digit,
            // letter case or letter after `ATATT`, and DNA, which is written
            // with A, C, G and T only.
            "Atlassian API tokens start with ATATT3xFfGF0 (see the docs).".to_string(),
            "a token looks like ATATT3xFfGF0...=ABCD1234".to_string(),
            format!("ATATT3x{}", g.text(URLSAFE, 19)),
            format!("ATATT2x{}", g.text(URLSAFE, 171)),
            format!("atatt3x{}", g.text(URLSAFE, 171)),
            format!("ATATT3X{}", g.text(URLSAFE, 171)),
            format!("ATATT3{}", g.text(URLSAFE, 171)),
            format!("{}ATATTTATATCGATATT{}", g.text("ACGT", 200), g.text("ACGT", 200)),
            // OpenAI: a marker one letter off, 19 characters on either side
            // of it, the marker in base64 text with no `sk-`, a document's
            // shortened key, and hyphenated names that hold `sk-`.
            format!("sk-{}T3BlbkFI{}", g.text(ALNUM, 20), g.text(ALNUM, 20)),
            format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 19), g.text(ALNUM, 20)),
            format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 19)),
            format!("sk-{}t3blbkfj{}", g.text(ALNUM, 20), g.text(ALNUM, 20)),
            "OpenAI in base64 is T3BlbkFJ, and \"OpenAI rocks\" is T3BlbkFJIHJvY2tz".to_string(),
            "a legacy key looks like sk-...T3BlbkFJ... (51 characters)".to_string(),
            "desk-booking-service-config-loader task-runner-harness-for-everything-T3BlbkFJ".to_string(),
        ];
        for input in near {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11d_the_named_limits_stay() {
        // Secrets of these two families that the rule and the branch do not
        // take, named in the module doc and §11 of docs/intentions-v1.md and
        // pinned so a change shows: a Bitbucket access token
        // (`ATCTT3xFfGN0…`) and app password (`ATBB…`), as users report
        // them, and an `sk-` key with no `T3BlbkFJ` (a secondary source says
        // some legacy keys had none; `main` keeps all three as well).
        let g = Gen::new(1504);
        for input in [
            format!("ATCTT3xFfGN0{}={}", g.text(URLSAFE, 171), g.text("0123456789ABCDEF", 8)),
            format!("ATBB{}", g.text(ALNUM, 28)),
            format!("sk-{}", g.text(ALNUM, 48)),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11d_long_runs_of_the_new_prefixes_are_searched_in_bounded_time() {
        // The new rule starts at `ATATT3x` and the new branch at `sk-`; 256
        // KiB runs of those words, with and without what follows them, must
        // not cost a search per word to the end of the run.
        let g = Gen::new(1506);
        let key = format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 20));
        let token = format!("{} ", fake("atlassian-api-token", &g).0);
        for unit in ["sk-".to_string(), "sk-a".to_string(), format!("sk-{}", g.text(ALNUM, 20)), format!("sk-{}T3BlbkFJ", g.text(ALNUM, 20)), "T3BlbkFJ".to_string(), key, "ATATT3x".to_string(), "ATATT3xFfGF0=".to_string(), token] {
            let input = unit.repeat(256 * 1024 / unit.len());
            let started = std::time::Instant::now();
            let _ = text_of(&input);
            assert!(started.elapsed() < std::time::Duration::from_secs(5), "{unit:?}: {:?}", started.elapsed());
        }
    }

    /// Not a test. The CPU time this thread has used, in seconds (F-B11d's
    /// attack round): other tests and the machine's load do not count, as
    /// they would with `Instant`. It calls `clock_gettime` with the thread's
    /// CPU clock (16 on macOS, `_time.h`; 3 on Linux, `linux/time.h`) in the
    /// C library the standard library already links, so no crate is added.
    /// On other targets it reads wall time, which is never less.
    fn f_b11d_attack_cpu_seconds() -> f64 {
        #[cfg(all(any(target_os = "macos", target_os = "linux"), target_pointer_width = "64"))]
        {
            #[repr(C)]
            struct Timespec {
                seconds: i64,
                nanoseconds: i64,
            }
            #[cfg(target_os = "macos")]
            type ClockId = u32;
            #[cfg(target_os = "linux")]
            type ClockId = i32;
            #[cfg(target_os = "macos")]
            const THREAD_CPU: ClockId = 16;
            #[cfg(target_os = "linux")]
            const THREAD_CPU: ClockId = 3;
            extern "C" {
                fn clock_gettime(clock: ClockId, now: *mut Timespec) -> i32;
            }
            let mut now = Timespec { seconds: 0, nanoseconds: 0 };
            // SAFETY: `now` is a writable `struct timespec` (two 64-bit
            // fields on these targets), and the clock is the platform's
            // thread CPU clock.
            let done = unsafe { clock_gettime(THREAD_CPU, &mut now) };
            assert_eq!(done, 0, "clock_gettime");
            now.seconds as f64 + now.nanoseconds as f64 / 1e9
        }
        #[cfg(not(all(any(target_os = "macos", target_os = "linux"), target_pointer_width = "64")))]
        {
            static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
        }
    }

    /// Not a test. About a megabyte of lines of about 1 KB: `unit()` written
    /// `n` times, then `end()` (the shape of F-B11d's attack round, S2).
    fn f_b11d_attack_nested_lines(unit: impl Fn() -> String, n: usize, end: impl Fn() -> String) -> String {
        let mut text = String::new();
        while text.len() < 1_000_000 - 2_000 {
            for _ in 0..n {
                text.push_str(&unit());
            }
            text.push_str(&end());
            text.push('\n');
        }
        text
    }

    #[test]
    fn f_b11d_attack_nested_lines_of_the_new_prefixes_cost_little_cpu() {
        // F-B11d's attack round, S2: lines of about 1 KB of glued `sk-`
        // units, or of `ATATT3x`, ending in a key or a token. Each unit
        // starts a match that runs to the line's end, inside the 1,024-byte
        // rescan window, so a search per unit cost about a second per
        // megabyte. Each rule alone must search a megabyte of them in
        // little CPU time: at `b19ecdd` each took 0.28 to 0.96 s of this
        // thread's CPU time in a test build (load 25 to 41), and with the
        // fix 0.005 to 0.013 s, so the bound of 0.1 s is wide on both sides.
        // The `sk-proj-` lines are `main`'s own shape of the same rule.
        let g = Gen::new(1520);
        let key = || format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 20));
        let units = ["sk-", "sk-_", "-sk-", "sk--", "_sk-"];
        let texts = [
            ("openai-key", "sk- 325 times", f_b11d_attack_nested_lines(|| "sk-".to_string(), 325, key)),
            ("openai-key", "mixed units 263 times", f_b11d_attack_nested_lines(|| units[g.below(units.len())].to_string(), 263, key)),
            ("atlassian-api-token", "ATATT3x 146 times", f_b11d_attack_nested_lines(|| "ATATT3x".to_string(), 146, || fake("atlassian-api-token", &g).0)),
            ("openai-key", "sk-proj- 128 times", f_b11d_attack_nested_lines(|| "sk-proj-".to_string(), 128, String::new)),
        ];
        for (id, name, text) in texts {
            let rule = RULES.iter().find(|rule| rule.id == id).expect(id);
            let one = compile(&[Rule { id: rule.id, pattern: rule.pattern }]).expect(id);
            let started = f_b11d_attack_cpu_seconds();
            let out = redact_with(&text, Some(&one));
            let spent = f_b11d_attack_cpu_seconds() - started;
            assert!(matches!(&out, Redacted::Text { counts, .. } if counts.first().is_some_and(|(found, _)| *found == id)), "{name}");
            assert!(spent < 0.1, "{name}: {spent:.3} s of CPU");
        }
    }

    #[test]
    fn f_b11d_attack_a_match_of_a_rule_that_resumes_at_its_end_holds_every_match_inside_it() {
        // `RESUME_AT_MATCH_END` (F-B11d's attack round): for each rule on
        // it, a match that starts inside another of its matches ends where
        // that one ends, so the search may start again at its end. Every
        // match is found by starting at every byte of texts made of the
        // rules' fakes (each `openai-key` prefix and the legacy key,
        // Atlassian tokens) and of glued `sk-`, `sk-proj-` and `ATATT3x`
        // units, the marker, `_`, `-`, `=` and runs of base64url, apart or
        // run together.
        use super::RESUME_AT_MATCH_END;
        let ids: Vec<&str> = RULES.iter().map(|rule| rule.id).collect();
        assert!(RESUME_AT_MATCH_END.iter().all(|id| ids.contains(id)), "{RESUME_AT_MATCH_END:?}");
        for id in RESUME_AT_MATCH_END {
            let rule = RULES.iter().find(|rule| rule.id == id).expect(id);
            let compiled = compile(&[Rule { id: rule.id, pattern: rule.pattern }]).expect(id);
            let regex = &compiled[0].1;
            let mut nested = 0;
            for seed in 0..300u64 {
                let g = Gen::new(seed + 26_000);
                let mut text = String::new();
                for _ in 0..2 + g.below(10) {
                    let piece = match g.below(8) {
                        0 => fake("openai-key", &g).0,
                        1 => fake("atlassian-api-token", &g).0,
                        2 => ["sk-", "sk-_", "-sk-", "sk--", "_sk-", "sk-proj-", "sk-svcacct-", "sk-admin-", "ATATT3x"][g.below(9)].repeat(1 + g.below(12)),
                        3 => "T3BlbkFJ".to_string(),
                        4 => g.text(URLSAFE, g.below(30)),
                        5 => ["=", "_", "-", "=-_"][g.below(4)].to_string(),
                        _ => ["", "", " ", "\n", ".", "+", "/"][g.below(7)].to_string(),
                    };
                    text.push_str(&piece);
                }
                let starts: Vec<(usize, usize)> = (0..text.len())
                    .filter_map(|at| regex.find_at(&text, at).filter(|found| found.start() == at).map(|found| (found.start(), found.end())))
                    .collect();
                for &(start, end) in &starts {
                    for &(inner, inner_end) in starts.iter().filter(|(inner, _)| start < *inner && *inner < end) {
                        nested += 1;
                        assert_eq!(inner_end, end, "{id} seed {seed}: {inner} in {start}..{end} of {text:?}");
                    }
                }
            }
            assert!(nested > 200, "{id}: only {nested} nested matches");
        }
    }

    #[test]
    fn f_b11d_attack_an_encoded_equals_sign_does_not_keep_the_suffix() {
        // F-B11d's attack round, A2: an Atlassian token whose `=` is written
        // `%3D` (a URL's query) or `\u003d` (JSON that escapes HTML
        // characters, as Gson does by default) loses its 8 hex digits too,
        // in either letter case. Seven hex digits after it stay, as text
        // that is not this shape. The search still starts again at a
        // match's end: a match that starts inside another, encoded suffix
        // or not, ends where that one ends.
        let g = Gen::new(1522);
        for eq in ["%3D", "%3d", "\\u003d", "\\u003D"] {
            let token = fake("atlassian-api-token", &g).0;
            let (head, suffix) = token.split_at(token.len() - 9);
            assert!(suffix.starts_with('='), "{token}");
            let encoded = format!("{head}{eq}{}", &suffix[1..]);
            for text in [
                format!("GET https://x.example/rest/api/3/search?t={encoded}&jql=x"),
                format!("{{\"value\":\"{encoded}\",\"n\":1}}"),
                format!("{encoded}\n"),
            ] {
                let want = text.replace(&encoded, REDACTED);
                assert_eq!(text_of(&text), (want, vec![("atlassian-api-token", 1)]), "{text:?}");
            }
            let short = format!("{head}{eq}{}", &suffix[1..8]);
            let text = format!("t={short}&x");
            let want = format!("t={REDACTED}{eq}{}&x", &suffix[1..8]);
            assert_eq!(text_of(&text), (want, vec![("atlassian-api-token", 1)]), "{text:?}");
        }
        let rule = RULES.iter().find(|rule| rule.id == "atlassian-api-token").expect("rule");
        let compiled = compile(&[Rule { id: rule.id, pattern: rule.pattern }]).expect("rule");
        let regex = &compiled[0].1;
        let mut nested = 0;
        for seed in 0..300u64 {
            let g = Gen::new(seed + 27_000);
            let mut text = String::new();
            for _ in 0..2 + g.below(10) {
                let piece = match g.below(6) {
                    0 => fake("atlassian-api-token", &g).0,
                    1 => "ATATT3x".repeat(1 + g.below(12)),
                    2 => format!("{}{}", ["%3D", "%3d", "\\u003d", "\\u003D", "="][g.below(5)], g.text("0123456789ABCDEFabcdef", 6 + g.below(4))),
                    3 => g.text(URLSAFE, g.below(30)),
                    _ => ["", "", " ", "&", "\\", "%", "\""][g.below(7)].to_string(),
                };
                text.push_str(&piece);
            }
            let starts: Vec<(usize, usize)> = (0..text.len())
                .filter_map(|at| regex.find_at(&text, at).filter(|found| found.start() == at).map(|found| (found.start(), found.end())))
                .collect();
            for &(start, end) in &starts {
                for &(inner, inner_end) in starts.iter().filter(|(inner, _)| start < *inner && *inner < end) {
                    nested += 1;
                    assert_eq!(inner_end, end, "seed {seed}: {inner} in {start}..{end} of {text:?}");
                }
            }
        }
        assert!(nested > 200, "only {nested} nested matches");
    }

    #[test]
    fn f_b11d_attack_an_encoded_suffix_ends_at_a_word_edge() {
        // The suffix after an encoded `=` is taken only when its 8 hex
        // digits end at a word edge. A token right after a suffix whose last
        // digit is `A` goes too (taking that `A` hid it), and 8 hex digits
        // followed by a letter, digit or `_` stay.
        let g = Gen::new(1523);
        let token = fake("atlassian-api-token", &g).0;
        let head = format!("ATATT3x{}", g.text(URLSAFE, 30));
        let text = format!("{head}\\u003Da4E3aB7{token}\n");
        let want = format!("{REDACTED}\\u003Da4E3aB7{REDACTED}\n");
        assert_eq!(text_of(&text), (want, vec![("atlassian-api-token", 2)]), "{text:?}");
        for after in ["x", "9", "_"] {
            let text = format!("{head}%3D031D38D6{after} ok");
            let want = format!("{REDACTED}%3D031D38D6{after} ok");
            assert_eq!(text_of(&text), (want, vec![("atlassian-api-token", 1)]), "{text:?}");
        }
    }

    /// Not a test. One fake of an F-B11e1 shape, built here at test time:
    /// the text, the value that must not survive, and the rule that counts
    /// it alone. Shapes: 0 SQL Server's `PASSWORD = N'…'` (L2); 1 the
    /// function form `PASSWORD('…')` (L3); 2 MySQL's `REPLACE '…'` (L4); 3
    /// single-dash, joined and camel-case password flags (L7); 4 a `_PASS`
    /// or `MYSQL_PWD` name and a space after `$env:`, `ENV`, `setenv` or
    /// `set` (L8); 5 `mysql` behind `docker
    /// compose exec`, `docker run`, `ssh` or `timeout`; 6 a bare value that
    /// starts with a symbol; 7 `aws configure set`. A text that a rule reads
    /// at a line's start has a line before it, so the contexts' prefixes
    /// leave that line's start in place.
    fn fake_f_b11e1(shape: usize, g: &Gen) -> (String, String, &'static str) {
        const REST: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#%*+-./:=?@^_~";
        let pick = |g: &Gen, items: &[&str]| items[g.below(items.len())].to_string();
        let value = |g: &Gen| format!("{}{}", g.text(ALNUM, 1), g.text(REST, 11 + g.below(30)));
        let secret = value(g);
        let quoted = match g.below(3) {
            0 => secret.clone(),
            1 => format!("'{secret}'"),
            _ => format!("\"{secret}\""),
        };
        match shape {
            0 => {
                let text = match g.below(4) {
                    0 => format!("CREATE LOGIN app_user WITH PASSWORD = N'{secret}';"),
                    1 => format!("ALTER LOGIN app_user WITH PASSWORD = N'{secret}' OLD_PASSWORD = N'{}';", value(g)),
                    2 => format!("sqlcmd -S db1 -Q \"CREATE LOGIN app WITH PASSWORD=N'{secret}', CHECK_POLICY=OFF\""),
                    _ => format!("ALTER LOGIN [app] WITH PASSWORD = N'{secret}' MUST_CHANGE, CHECK_EXPIRATION = ON;"),
                };
                (text, secret, "secret-assignment")
            }
            1 => {
                let (text, rule) = match g.below(6) {
                    0 => (format!("SET PASSWORD FOR 'app'@'%' = PASSWORD('{secret}');"), "sql-password"),
                    1 => (format!("SET PASSWORD = PASSWORD('{secret}');"), "sql-password"),
                    2 => (format!("CREATE USER app@'%' IDENTIFIED VIA ed25519 USING PASSWORD('{secret}');"), "sql-password"),
                    3 => (format!("ALTER USER app IDENTIFIED VIA mysql_native_password AS PASSWORD(\"{secret}\");"), "sql-password"),
                    4 => (format!("SET PASSWORD FOR app@localhost = OLD_PASSWORD('{secret}');"), "sql-password"),
                    _ => (format!("set password = password('{secret}');"), "secret-assignment"),
                };
                (text, secret, rule)
            }
            2 => {
                let new = value(g);
                let text = match g.below(6) {
                    0 => format!("ALTER USER CURRENT_USER() IDENTIFIED BY '{new}' REPLACE '{secret}' RETAIN CURRENT PASSWORD;"),
                    1 => format!("mysql> SET PASSWORD = '{new}' REPLACE '{secret}';"),
                    2 => format!("alter user app identified with caching_sha2_password by '{new}'\n  replace '{secret}';"),
                    3 => format!("ALTER USER USER() IDENTIFIED BY RANDOM PASSWORD REPLACE '{secret}';"),
                    4 => format!("mysql> SET PASSWORD TO RANDOM REPLACE \"{secret}\";"),
                    _ => format!("mysql -e \"ALTER USER USER() IDENTIFIED BY '{new}' REPLACE '{secret}'\""),
                };
                (text, secret, "sql-password")
            }
            3 => {
                let flag = pick(g, &["-password", "--db_password", "--dbpassword", "--adminPassword", "-adminPassword", "--DB-PASSWORD", "-passwd"]);
                let text = match g.below(3) {
                    0 => format!("$ ./tool connect {flag} {quoted} -host db1"),
                    1 => format!("$ app serve {flag}\t{quoted}"),
                    _ => format!("$ java -jar admin.jar -user admin {flag} {quoted}"),
                };
                (text, secret, "secret-assignment")
            }
            4 => {
                let name = pick(g, &["DB_PASS", "SMTP_PASS", "RABBITMQ_DEFAULT_PASS", "MYSQL_PWD"]);
                let text = match g.below(6) {
                    0 => format!("PS> ${}:{name} = \"{secret}\"", pick(g, &["env", "Env", "ENV"])),
                    1 => format!("# Dockerfile\nENV {name} {quoted}\n"),
                    2 => format!("% setenv {name} {quoted}"),
                    3 => format!("~> set {} {name} {quoted}", pick(g, &["-gx", "-x", "-Ux", "--global --export"])),
                    4 => format!("#!/bin/csh\nsetenv {name} {quoted}\n"),
                    _ => format!("PS C:\\> $Env:{name} ='{secret}'"),
                };
                (text, secret, "shell-secret-setting")
            }
            5 => {
                let prog = pick(g, &["mysql", "mysqldump", "mysqladmin", "mariadb"]);
                let text = match g.below(8) {
                    0 => format!("$ docker compose exec db {prog} -uroot -p{quoted} app_db"),
                    1 => format!("$ docker-compose exec -T db {prog} -u root -p{quoted} app_db < dump.sql"),
                    2 => format!("$ docker compose -f compose.dev.yml exec db {prog} -p{quoted} app_db"),
                    3 => format!("$ docker run --rm -it mysql:8 {prog} -h db.internal -uroot -p{quoted}"),
                    4 => format!("$ ssh db1 {prog} -uroot -p{quoted} app_db"),
                    5 => format!("$ ssh -p 2222 deploy@db1 {prog} -p{quoted} app_db"),
                    6 => format!("$ timeout 10 {prog} -uroot -p{quoted} -e 'select 1'"),
                    _ => format!("$ timeout -s KILL 30s {prog} -p{quoted} ping"),
                };
                (text, secret, "wrapped-mysql-password")
            }
            6 => {
                let any = pick(g, &["-", "=", "\\!", "\\%", "\\&"]);
                let escaped = pick(g, &["\\!", "\\%", "\\&", "\\#"]);
                match g.below(5) {
                    0 => {
                        let v = format!("{any}{secret}");
                        (format!("$ mysql -uroot -p{v} app_db"), v, "mysql-password")
                    }
                    1 => {
                        let v = format!("{any}{secret}");
                        (format!("$ curl -s -u admin:{v} https://api.example.test/v1"), v, "curl-user-password")
                    }
                    2 => {
                        let v = format!("{escaped}{secret}");
                        (format!("$ tool connect --password {v}"), v, "secret-assignment")
                    }
                    3 => {
                        let v = format!("{escaped}{secret}");
                        (format!("$ docker login -u someone -p {v} registry.example.test"), v, "secret-assignment")
                    }
                    _ => {
                        let v = format!("{escaped}{secret}");
                        (format!("export DB_PASS={v}"), v, "secret-assignment")
                    }
                }
            }
            _ => {
                let key = g.text(BASE64, 40);
                let text = match g.below(4) {
                    0 => format!("$ aws configure set aws_secret_access_key {key}"),
                    1 => format!("$ aws configure set profile.dev.aws_secret_access_key {key} --profile dev"),
                    2 => format!("$ aws configure set default.aws_secret_access_key {key}"),
                    _ => format!("$ aws configure set --profile ci aws_secret_access_key {key}"),
                };
                (text, key, "shell-secret-setting")
            }
        }
    }

    /// Not a test. As `check_f_b11a_shape`, for one F-B11e1 shape: 40 fakes
    /// in the 8 contexts lose every 8 characters in a row of their value,
    /// and alone are counted by the shape's rule; each exact case gives its
    /// text and counts, and a second pass leaves that text; each near miss
    /// and stated miss comes back byte for byte with no count.
    /// One exact case of an F-B11e1 shape: the input, the output and the
    /// counts.
    type F11e1Case = (String, String, Vec<(&'static str, usize)>);

    fn check_f_b11e1_shape(shape: usize, exact: &[F11e1Case], near: &[String]) {
        for seed in 0..40u64 {
            let g = Gen::new(seed * 1000 + 15 + shape as u64);
            let (planted, secret, rule) = fake_f_b11e1(shape, &g);
            for input in contexts(&planted) {
                let (out, counts) = text_of(&input);
                assert!(leaks(&out, &secret).is_none(), "shape {shape} seed {seed}: {input:?} -> {out:?}");
                assert!(!counts.is_empty(), "shape {shape} seed {seed}: {input:?}");
            }
            let (_, counts) = text_of(&planted);
            assert!(counts.iter().any(|(id, n)| *id == rule && *n >= 1), "shape {shape} seed {seed}: {planted:?} {counts:?}");
        }
        for (input, output, counts) in exact {
            assert_eq!(text_of(input), (output.clone(), counts.clone()), "shape {shape}: {input:?}");
            assert_eq!(&text_of(output).0, output, "shape {shape}, a second pass: {input:?}");
        }
        for input in near {
            assert_eq!(text_of(input), (input.clone(), vec![]), "shape {shape}: {input:?}");
        }
    }

    /// Not a test. Each `(input, output, counts)` with one count of `rule`,
    /// as owned strings.
    fn f_b11e1_exact(rule: &'static str, list: &[(String, &str)]) -> Vec<F11e1Case> {
        list.iter().map(|(input, output)| (input.clone(), output.to_string(), vec![(rule, 1)])).collect()
    }

    #[test]
    fn f_b11e1_a_sql_server_unicode_password_goes_and_its_n_stays() {
        // L2 (F-B11a's attack round): SQL Server writes a Unicode string
        // `N'…'` (CREATE LOGIN `PASSWORD = { 'password' | hashed_password
        // HASHED }`, ALTER LOGIN's `OLD_PASSWORD = 'oldpassword'`; "the `N`
        // prefix must be uppercase"). `main` took the `N` as a bare value
        // and kept the quoted text after it.
        let (v, w) = (made_up(1601), made_up(1602));
        let mut exact = f_b11e1_exact("secret-assignment", &[
            (format!("CREATE LOGIN app WITH PASSWORD = N'{v}';"), "CREATE LOGIN app WITH PASSWORD = N'[REDACTED]';"),
            (format!("PASSWORD=N'{v}', CHECK_POLICY=OFF"), "PASSWORD=N'[REDACTED]', CHECK_POLICY=OFF"),
        ]);
        exact.push((
            format!("ALTER LOGIN app WITH PASSWORD = N'{v}' OLD_PASSWORD = N'{w}';"),
            "ALTER LOGIN app WITH PASSWORD = N'[REDACTED]' OLD_PASSWORD = N'[REDACTED]';".to_string(),
            vec![("secret-assignment", 2)],
        ));
        let near = owned(&["SELECT N'abc' AS name;", "WHERE login = N'app_user'", "PASSWORD = N''"]);
        check_f_b11e1_shape(0, &exact, &near[..2]);
        // An empty `N''` is as on `main`: the `N` goes and is counted.
        assert_eq!(text_of(&near[2]), ("PASSWORD = [REDACTED]''".to_string(), vec![("secret-assignment", 1)]));
    }

    #[test]
    fn f_b11e1_a_password_function_s_value_goes() {
        // L3: MySQL's and MariaDB's `PASSWORD('…')` and `OLD_PASSWORD('…')`
        // hold the password's literal text (MariaDB SET PASSWORD, CREATE
        // USER `{USING|AS} PASSWORD('password')`). In capitals anywhere; in
        // any letter case after a secret name and `=`.
        let v = made_up(1603);
        let mut exact = f_b11e1_exact("sql-password", &[
            (format!("SET PASSWORD FOR 'app'@'%' = PASSWORD('{v}');"), "SET PASSWORD FOR 'app'@'%' = PASSWORD('[REDACTED]');"),
            (format!("CREATE USER safe@'%' IDENTIFIED VIA ed25519 USING PASSWORD('{v}');"), "CREATE USER safe@'%' IDENTIFIED VIA ed25519 USING PASSWORD('[REDACTED]');"),
            (format!("SELECT PASSWORD(\"{v}\");"), "SELECT PASSWORD(\"[REDACTED]\");"),
            (format!("SET PASSWORD FOR app = OLD_PASSWORD( '{v}' );"), "SET PASSWORD FOR app = OLD_PASSWORD( '[REDACTED]' );"),
        ]);
        // After a secret name and `=`, any letter case, under
        // `secret-assignment`; in capitals there, under both rules.
        exact.push((format!("set password = password('{v}');"), "set password = password('[REDACTED]');".to_string(), vec![("secret-assignment", 1)]));
        exact.push((
            format!("SET PASSWORD = PASSWORD('{v}');"),
            "SET PASSWORD = PASSWORD('[REDACTED]');".to_string(),
            vec![("secret-assignment", 1), ("sql-password", 1)],
        ));
        // A call in code with a lower-case name stays (a form field, a
        // prompt), and so does an empty call; stated miss: MariaDB's
        // lower-case `using password('…')`.
        let near = vec![
            "Form::password('password')".to_string(),
            "{!! Form::password('password', ['class' => 'form-control']) !!}".to_string(),
            "const pw = await prompts.password('Your password?');".to_string(),
            "SELECT PASSWORD(); SELECT PASSWORD('');".to_string(),
            format!("create user safe@'%' identified via ed25519 using password('{v}');"),
        ];
        check_f_b11e1_shape(1, &exact, &near);
    }

    #[test]
    fn f_b11e1_a_replace_clause_s_current_password_goes() {
        // L4: MySQL 8.4's `REPLACE 'current_auth_string'` after `IDENTIFIED
        // BY '…'`, `IDENTIFIED BY RANDOM PASSWORD` or SET PASSWORD's `=
        // '…'` and `TO RANDOM`: "the account current password to be
        // replaced, as a cleartext (unencrypted) string".
        let (v, w) = (made_up(1604), made_up(1605));
        let both = vec![("secret-assignment", 1), ("sql-password", 1)];
        let exact = vec![
            (
                format!("ALTER USER CURRENT_USER() IDENTIFIED BY '{w}' REPLACE '{v}' RETAIN CURRENT PASSWORD;"),
                "ALTER USER CURRENT_USER() IDENTIFIED BY '[REDACTED]' REPLACE '[REDACTED]' RETAIN CURRENT PASSWORD;".to_string(),
                both.clone(),
            ),
            (format!("SET PASSWORD = '{w}' REPLACE '{v}';"), "SET PASSWORD = '[REDACTED]' REPLACE '[REDACTED]';".to_string(), both.clone()),
            (
                format!("SET PASSWORD FOR 'app'@'%' = '{w}' REPLACE \"{v}\";"),
                format!("SET PASSWORD FOR 'app'@'%' = '{w}' REPLACE \"[REDACTED]\";"),
                vec![("sql-password", 1)],
            ),
            (
                format!("ALTER USER USER() IDENTIFIED BY RANDOM PASSWORD REPLACE '{v}';"),
                "ALTER USER USER() IDENTIFIED BY RANDOM PASSWORD REPLACE '[REDACTED]';".to_string(),
                vec![("sql-password", 1)],
            ),
            (format!("SET PASSWORD TO RANDOM REPLACE '{v}';"), "SET PASSWORD TO RANDOM REPLACE '[REDACTED]';".to_string(), vec![("sql-password", 1)]),
        ];
        // `REPLACE` as a word, a statement or a function, and in prose.
        let near = owned(&[
            "replace 'foo' with 'bar' in every file",
            "SELECT REPLACE('a-b', '-', '_'); REPLACE INTO t VALUES ('x');",
            "sorted by 'name', then replace 'a' by 'b'",
            "s.replace('identified', 'by')",
        ]);
        check_f_b11e1_shape(2, &exact, &near);
    }

    #[test]
    fn f_b11e1_single_dash_joined_and_camel_case_password_flags_go() {
        // L7, the rest: Go's flag package reads `-flag x` as `--flag x`
        // ("One or two dashes may be used; they are equivalent"), and a
        // flag's name may join its words with `_`, with nothing or in camel
        // case. `--no-password` and its joined forms are switches, and a
        // name glued to `-file`, `-stdin` or `less` is another flag.
        let v = made_up(1606);
        let exact = f_b11e1_exact("secret-assignment", &[
            (format!("tool -password {v} -host db1"), "tool -password [REDACTED] -host db1"),
            (format!("app --db_password {v}"), "app --db_password [REDACTED]"),
            (format!("app --dbpassword '{v}'"), "app --dbpassword '[REDACTED]'"),
            (format!("app --adminPassword \"{v}\""), "app --adminPassword \"[REDACTED]\""),
            (format!("New-Thing -AdminPassword {v}"), "New-Thing -AdminPassword [REDACTED]"),
            (format!("tool -passwd {v}"), "tool -passwd [REDACTED]"),
        ]);
        let near = owned(&[
            "tool -password",
            "tool -password=",
            "pg_dump --no-password appdb; tool --nopassword host; tool --no_password host; tool --noPassword host",
            "tool --password-file /run/secrets/db --password-stdin",
            "use --passwordless login; a one-time-password generator; x-password y",
            "tool -password $DB_PASS",
        ]);
        check_f_b11e1_shape(3, &exact, &near);
        // Pinned cost (the step's known cost): a help line's type word goes.
        // A PowerShell expression after the flag stays, with no count (the
        // attack round's m1).
        assert_eq!(text_of("  -password string\n    \tthe database password"), ("  -password [REDACTED]\n    \tthe database password".to_string(), vec![("secret-assignment", 1)]));
        assert_eq!(
            text_of("New-LocalUser -Name app -Password (ConvertTo-SecureString $p -AsPlainText -Force)"),
            ("New-LocalUser -Name app -Password (ConvertTo-SecureString $p -AsPlainText -Force)".to_string(), vec![])
        );
    }

    #[test]
    fn f_b11e1_a_pass_name_and_a_space_goes() {
        // L8: a `_PASS` or `MYSQL_PWD` name with a space instead of `=`:
        // PowerShell's `$Env:<variable-name> = "<new-value>"`, Dockerfile's
        // `ENV <key> <value>`, csh's `setenv name value` and fish's `set -gx
        // NAME VALUE`. The name stays in capitals.
        let v = made_up(1607);
        let exact = f_b11e1_exact("shell-secret-setting", &[
            (format!("$env:DB_PASS = \"{v}\""), "$env:DB_PASS = \"[REDACTED]\""),
            (format!("$Env:MYSQL_PWD = '{v}'"), "$Env:MYSQL_PWD = '[REDACTED]'"),
            (format!("FROM mysql:8\nENV MYSQL_PWD {v}\n"), "FROM mysql:8\nENV MYSQL_PWD [REDACTED]\n"),
            (format!("setenv DB_PASS {v}"), "setenv DB_PASS [REDACTED]"),
            (format!("set -gx DB_PASS {v}"), "set -gx DB_PASS [REDACTED]"),
        ]);
        // Other names, no value, a variable, a name not in capitals, and a
        // constant in indented code.
        let near = owned(&[
            "ENV NODE_ENV production\nENV PATH /usr/local/bin:$PATH",
            "setenv PATH /usr/bin; set -gx EDITOR vim; set -gx PATH $PATH $HOME/bin",
            "$env:Path = \"C:\\bin\"",
            "set -gx DB_PASS\nENV DB_PASS $DB_PASS",
            "setenv db_pass x1; ENV Db_Pass x2",
            "    DEVSTAT_MATCH_PASS = 0x04,\n        const FLAGS_PASS = sys::IORING_MSG_RING_FLAGS_PASS;",
            "FIRST_PASS: u32",
        ]);
        check_f_b11e1_shape(4, &exact, &near);
        // Stated misses, as on `main`: a secret-named name (not `_PASS` or
        // `MYSQL_PWD`) after `ENV`, `setenv` or `set -gx` and a space; and a
        // dotenv line's spaces around `=`, which F-B11a's locked near miss
        // `FIRST_PASS = 1` keeps (a constant in code).
        for input in [
            format!("ENV MYSQL_ROOT_PASSWORD {v}"),
            format!("setenv API_TOKEN {v}"),
            format!("set -gx GITHUB_TOKEN {v}"),
            format!("DB_PASS = {v}\n"),
            format!("export SMTP_PASS = \"{v}\""),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_mysql_behind_a_wrapper_goes() {
        // F-B11a's senior review: `docker compose exec SERVICE COMMAND`
        // (with the global flags before `exec`), `docker-compose`, `docker
        // run [OPTIONS] IMAGE [COMMAND]`, ssh's `destination [command]` and
        // `timeout [option]... duration command`. For `docker run`, `ssh` and
        // `timeout`, the program follows a word that is not a flag (the
        // image, the destination or the duration).
        let v = made_up(1608);
        let exact = f_b11e1_exact("wrapped-mysql-password", &[
            (format!("docker compose exec db mysql -uroot -p{v} app"), "docker compose exec db mysql -uroot -p[REDACTED] app"),
            (format!("docker-compose exec -T db mysqldump -p{v} app > a.sql"), "docker-compose exec -T db mysqldump -p[REDACTED] app > a.sql"),
            (format!("docker compose -f compose.yml exec db mysql -p'{v}'"), "docker compose -f compose.yml exec db mysql -p'[REDACTED]'"),
            (format!("docker run --rm -it mysql:8 mysql -h db -uroot -p{v}"), "docker run --rm -it mysql:8 mysql -h db -uroot -p[REDACTED]"),
            (format!("ssh db1 mysql -uroot -p{v} app"), "ssh db1 mysql -uroot -p[REDACTED] app"),
            (format!("ssh -p 2222 deploy@db1 mysqldump -p{v} app"), "ssh -p 2222 deploy@db1 mysqldump -p[REDACTED] app"),
            (format!("timeout 10 mysql -uroot -p{v} app"), "timeout 10 mysql -uroot -p[REDACTED] app"),
            (format!("sudo timeout -s KILL 30s mysqladmin -p{v} ping"), "sudo timeout -s KILL 30s mysqladmin -p[REDACTED] ping"),
        ]);
        // A port or a name after a flag, a host named `mysql`, a password
        // prompt, and a quoted remote command (stated miss).
        let near = vec![
            "docker run --name db -p 3306:3306 -d mysql:8".to_string(),
            "docker run -d -p3306:3306 --name mysql mysql:8".to_string(),
            "docker compose up -d mysql && docker compose ps -a".to_string(),
            "ssh mysql -p2222; ssh -p 2222 mysql".to_string(),
            "docker compose exec db mysql -uroot -p app".to_string(),
            "timeout 10 mysql -uroot -p app".to_string(),
            format!("ssh db1 'mysql -uroot -p{v} app'"),
        ];
        check_f_b11e1_shape(5, &exact, &near);
        // Pinned cost: a host named `mysql` after another flag's value, with
        // a port glued to `-p` after it, loses the port.
        assert_eq!(text_of("ssh -l root mysql -p2222"), ("ssh -l root mysql -p[REDACTED]".to_string(), vec![("wrapped-mysql-password", 1)]));
    }

    #[test]
    fn f_b11e1_a_bare_value_that_starts_with_a_symbol_goes() {
        // F-B11a's senior review: in `mysql`'s `-p` (the value is glued to
        // the flag) and after curl's `user:`, a value may start with `-` or
        // `=`; in those two and the `--password`, `docker login -p` and
        // `_PASS=` forms, with a backslash before a symbol (POSIX: "A
        // <backslash> that is not quoted shall preserve the literal value of
        // the following character").
        let v = made_up(1609);
        let exact = vec![
            (format!("mysql -uroot -p-{v} app"), "mysql -uroot -p[REDACTED] app".to_string(), vec![("mysql-password", 1)]),
            (format!("mysql -p={v}"), "mysql -p[REDACTED]".to_string(), vec![("mysql-password", 1)]),
            (format!("mysql -p\\%{v} app"), "mysql -p[REDACTED] app".to_string(), vec![("mysql-password", 1)]),
            (format!("curl -u admin:={v} https://x.test"), "curl -u admin:[REDACTED] https://x.test".to_string(), vec![("curl-user-password", 1)]),
            (format!("curl -u admin:-{v} https://x.test"), "curl -u admin:[REDACTED] https://x.test".to_string(), vec![("curl-user-password", 1)]),
            (format!("tool --password \\!{v}"), "tool --password [REDACTED]".to_string(), vec![("secret-assignment", 1)]),
            (format!("docker login -u me -p \\%{v} reg.example.test"), "docker login -u me -p [REDACTED] reg.example.test".to_string(), vec![("secret-assignment", 1)]),
            (format!("export DB_PASS=\\&{v}"), "export DB_PASS=[REDACTED]".to_string(), vec![("secret-assignment", 1)]),
        ];
        // Stated misses, as on `main`: a variable, a placeholder, a
        // template, a command's output, a next flag, Docker's `-` for
        // standard input, and an escape of a letter (`\n` in escaped text).
        let near = owned(&[
            "mysql -u root -p$MYSQL_PWD app; mysql -p<password> app; mysql -p[password] app",
            "mysql -p{password} app; mysql -p`cat $HOME/.pw` app",
            "curl -u admin:$TOKEN https://x.test; curl -u admin:<password> https://x.test",
            "tool --password -v; docker login -u me -p - registry.example.test",
            "tool --password \\nnext line",
        ]);
        check_f_b11e1_shape(6, &exact, &near);
    }

    #[test]
    fn f_b11e1_aws_configure_set_s_secret_goes() {
        // F-B11c's senior review, m4: `aws configure set varname value
        // [--profile profile-name]` (AWS CLI 2.44.10), a secret-named
        // variable with no access key id beside it.
        let g = Gen::new(1610);
        let (k, t) = (g.text(BASE64, 40), g.text(ALNUM, 60));
        let exact = f_b11e1_exact("shell-secret-setting", &[
            (format!("aws configure set aws_secret_access_key {k}"), "aws configure set aws_secret_access_key [REDACTED]"),
            (format!("aws configure set profile.dev.aws_secret_access_key {k} --profile dev"), "aws configure set profile.dev.aws_secret_access_key [REDACTED] --profile dev"),
            (format!("aws configure set --profile ci aws_session_token {t}"), "aws configure set --profile ci aws_session_token [REDACTED]"),
        ]);
        let near = owned(&[
            "aws configure set region us-east-1",
            "aws configure set default.s3.max_concurrent_requests 20",
            "aws configure get aws_secret_access_key",
            "aws configure set aws_secret_access_key",
        ]);
        check_f_b11e1_shape(7, &exact, &near);
    }

    #[test]
    fn f_b11e1_the_f_b14_near_misses_are_redacted_as_before() {
        // Must not (F-B11): no more redaction than on `main` on F-B14's
        // near misses, here with the new forms' words around them.
        for (input, output, counts) in [
            ("task_test_RunnerHarness", "ta[REDACTED]", vec![("stripe-key", 1)]),
            ("token:refresh_success", "token:[REDACTED]", vec![("secret-assignment", 1)]),
            ("password: string;", "password: [REDACTED];", vec![("secret-assignment", 1)]),
            ("-password: string;", "-password: [REDACTED];", vec![("secret-assignment", 1)]),
        ] {
            assert_eq!(text_of(input), (output.to_string(), counts), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_starting_at_the_secret_finds_what_starting_before_it_finds() {
        // The property `redact`'s search loop relies on (F-51.3b), for the
        // F-B11e1 rule and branches, whose matches start at a word before
        // their secret: glued layouts of the new shapes and F-B11a's, with
        // and without the term, give the same text and counts.
        // `mysql-password` is checked on its own, with no quote glued
        // between two shapes: its program's search for `-p` pairs quotes, so
        // a stray quote between two commands on one line lets one match run
        // over the next command and hide its password, on `main` too (a
        // stated miss, pinned by
        // `f_b11e1_a_stray_quote_between_two_mysql_commands_hides_the_second`).
        let rules = compile(RULES).expect("the rules compile");
        let (mysql, others): (Vec<_>, Vec<_>) = rules.into_iter().partition(|(id, _)| *id == "mysql-password" || *id == "wrapped-mysql-password");
        let glue = ["", "", " ", "\t", "\n", "x", "_", ":", "=", "'", "\"", "-", "é", "$ ", "; ", " | ", "N", "(", "\\"];
        let mut changed = [0, 0];
        for (n, rules, quotes) in [(0, &others, true), (1, &mysql, false)] {
            for seed in 0..3000u64 {
                let g = Gen::new(seed + 16_000);
                let mut input = String::new();
                for _ in 0..2 + g.below(4) {
                    let mut piece = glue[g.below(glue.len())];
                    if !quotes && (piece == "'" || piece == "\"") {
                        piece = " ";
                    }
                    input.push_str(piece);
                    let planted = if g.below(4) == 0 { fake_f_b11a(g.below(8), &g).0 } else { fake_f_b11e1(g.below(8), &g).0 };
                    input.push_str(&planted);
                }
                let Redacted::Text { text, counts } = super::redact_with(&input, Some(rules.as_slice())) else { panic!("withheld: {input:?}") };
                if text != input {
                    changed[n] += 1;
                }
                assert_eq!((text, counts), redact_without_the_term(&input, rules), "seed {seed}: {input:?}");
            }
        }
        eprintln!("changed {changed:?}");
        assert!(changed[0] >= 2900 && changed[1] >= 900, "{changed:?}");
    }

    #[test]
    fn f_b11e1_a_value_between_two_of_the_same_shape_is_not_hidden() {
        // F-B11a's lesson, for each F-B11e1 shape: two of its values on one
        // text, with a value of another listed rule between them, glued in
        // turn by nothing, a space and a line break: none of the three may
        // survive.
        for shape in 0..8 {
            for seed in 0..60u64 {
                let g = Gen::new(seed * 41 + 1600 + shape as u64);
                let (first, first_secret, _) = fake_f_b11e1(shape, &g);
                let (second, second_secret, _) = fake_f_b11e1(shape, &g);
                let other = EXPECTED[g.below(EXPECTED.len())];
                let (middle, middle_secret) = fake(other, &g);
                let glue = ["", " ", "\n"][g.below(3)];
                let input = format!("{first}{glue}{middle}{glue}{second}");
                let out = text_of(&input).0;
                // As in `f51_3b_tokens_run_together_leave_nothing_of_any_of_them`,
                // 8 characters that are also in the input outside the three
                // secrets are not a leak (`supabase-secret-key`'s `_secret_`
                // is in `aws_secret_access_key`).
                let rest = input.replace(first_secret.as_str(), " ").replace(middle_secret.as_str(), " ").replace(second_secret.as_str(), " ");
                for secret in [&first_secret, &middle_secret, &second_secret] {
                    let chars: Vec<char> = secret.chars().collect();
                    let piece = chars.windows(8).map(|w| w.iter().collect::<String>()).find(|p| out.contains(p.as_str()) && !rest.contains(p.as_str()));
                    assert!(piece.is_none(), "shape {shape} seed {seed} ({other}): {piece:?} of {input:?} -> {out:?}");
                }
            }
        }
    }

    #[test]
    fn f_b11e1_long_runs_of_the_new_words_cost_little_cpu() {
        // Each new form starts at a word or a line's start before its value:
        // 256 KiB runs of those words with no value, and a megabyte of lines
        // of about 1 KB of them that end in a value, must cost little of
        // this thread's CPU time through all the rules (D-103: about a
        // second per megabyte at most). Measured in the step's Status.
        let g = Gen::new(1611);
        let units = [
            "-password ", "--a_b_c_password ", "--xpassword --", "PASSWORD(", "PASSWORD = N", "set password = password(",
            "IDENTIFIED BY 'x' REPLACE ", "SET PASSWORD FOR x ", "$env:A_PASS = ", "ENV A_PASS \n", "setenv A_PASS ",
            "set -gx A_PASS ", "A_PASS = \n", "docker compose exec x ", "docker compose -f a ", "docker run x ", "ssh h ",
            "timeout 1 ", "aws configure set --profile p ", "aws configure set aws_secret_access_key ",
        ];
        let mut worst = (0.0, "");
        for unit in units {
            let run = unit.repeat(256 * 1024 / unit.len());
            let line = || format!("{}{} -p{}\n", unit.repeat(1000 / unit.len()), "mysql", g.text(ALNUM, 16));
            let mut lines = String::new();
            while lines.len() < 1_000_000 - 2_000 {
                lines.push_str(&line());
            }
            for text in [run, lines] {
                let started = f_b11d_attack_cpu_seconds();
                let _ = text_of(&text);
                let spent = f_b11d_attack_cpu_seconds() - started;
                if spent > worst.0 {
                    worst = (spent, unit);
                }
                assert!(spent < 1.0, "{unit:?}: {spent:.3} s of CPU for {} bytes", text.len());
            }
        }
        eprintln!("worst {:.3} s of CPU for {:?}", worst.0, worst.1);
    }

    #[test]
    fn f_b11e1_a_stray_quote_between_two_mysql_commands_hides_the_second() {
        // Stated miss, as on `main` (found by F-B11e1's property test):
        // `mysql-password`'s search for `-p` pairs quotes, so a stray `"`
        // pairs with the `"` after a later command's `-p`, and the first
        // match runs on to the `-p` after that, over the later password.
        let (a, b) = (made_up(1610), made_up(1611));
        let input = format!("$ mysql -u root app \"x$ mysqldump -h db -p\"{a}\" app $ mysqldump -u root -p\"{b}\" app");
        let out = format!("$ mysql -u root app \"x$ mysqldump -h db -p\"{a}\" app $ mysqldump -u root -p\"[REDACTED]\" app");
        assert_eq!(text_of(&input), (out, vec![("mysql-password", 1)]));
    }

    #[test]
    fn f_b11e1_a_backslash_run_after_a_flag_stays() {
        // A `\` before another `\` does not start a bare value: test code
        // and JSON write a command's quoted password with its quotes escaped
        // twice (`-p\\\"…\\\"`), and taking the backslashes kept the
        // password and removed only them (this repository's own sources,
        // F-B11e1's corpus run). The twice-escaped value itself is F-B11e2's
        // (L5, the rest), kept as on `main`.
        let v = made_up(1612);
        for input in [
            format!("$ mysql -u root -p\\\\\\\"{v}\\\\\\\" app"),
            format!("curl -u admin:\\\\\\\"{v}\\\\\\\" https://x.test"),
            format!("tool --password \\\\\\\"{v}\\\\\\\""),
            "mysql -p\\\\x app".to_string(),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_a_flag_s_path_after_a_wrapper_is_not_a_program() {
        // A word that starts with `-` is a flag, never `mysql-password`'s
        // program, even when it ends in a path's `/mysql`: after `ssh`,
        // `timeout` or `docker run`, a compiler's `-I…/mysql` or
        // `-L…/mysql` and a later `-pthread`, `-pipe` or `-pg` stay, as
        // F-B11a's locked near miss `gcc -I/usr/include/mysql main.c
        // -pthread -o app` stays with no wrapper (F-B11e1's corpus run
        // found the cost in this repository's own docs, a `docker run`
        // earlier on the line).
        for input in [
            "ssh build gcc -I/usr/include/mysql main.c -pthread -o app",
            "timeout 60 gcc -I/usr/include/mysql main.c -pthread -o app",
            "docker run --rm img gcc -I/usr/include/mysql main.c -pipe -o app",
            "docker run --rm img cc -L/usr/lib/mysql -pg x.c",
            "`docker run --name db img`, `gcc -I/usr/include/mysql … -pthread`",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
        let v = made_up(1613);
        for (input, out, rule) in [
            (format!("ssh db1 /usr/bin/mysql -uroot -p{v} app"), "ssh db1 /usr/bin/mysql -uroot -p[REDACTED] app", "wrapped-mysql-password"),
            (format!("timeout 10 ./bin/mysql -p{v} app"), "timeout 10 ./bin/mysql -p[REDACTED] app", "wrapped-mysql-password"),
            (format!("$ /opt/-x/mysql -p{v} app"), "$ /opt/-x/mysql -p[REDACTED] app", "mysql-password"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![(rule, 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_a_shell_setting_s_value_may_start_with_an_escaped_symbol() {
        // `shell-secret-setting` reads a bare value as the flag forms do: a
        // `\` before an ASCII punctuation character other than a quote or a
        // `\` may start it (POSIX: "A <backslash> that is not quoted shall
        // preserve the literal value of the following character"), and a
        // `\` before a letter or a character outside ASCII may not, there
        // and in the other three rules' bare values (stated misses, as on
        // `main`).
        let v = made_up(1614);
        for (input, out) in [
            (format!("% setenv DB_PASS \\!{v}"), "% setenv DB_PASS [REDACTED]"),
            (format!("$ aws configure set aws_secret_access_key \\%{v}"), "$ aws configure set aws_secret_access_key [REDACTED]"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("shell-secret-setting", 1)]), "{input:?}");
        }
        for input in [
            format!("% setenv DB_PASS \\n{v}"),
            format!("% setenv DB_PASS \\é{v}"),
            format!("$ mysql -u root -p\\é{v} app"),
            format!("curl -u admin:\\é{v} https://x.test"),
            format!("tool --password \\é{v}"),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_attack_wrapped_commands_on_one_long_line_cost_little_cpu() {
        // F-B11e1's attack round, M1: one line of many short commands behind
        // a wrapper word (`# ssh -x "mysql -p…" `, again and again), as a
        // Read of a minified file or one long log line can hold. A wrapper's
        // run of words kept a search alive to the line's end, so every match
        // scanned the rest of the line: about 3 s of CPU for 300 KB, and
        // past the hook's 5 s as a tool result. `main`'s `docker exec` form
        // did the same. Each line of 256 KiB must cost under half a second
        // of this thread's CPU time, and every value must go.
        let g = Gen::new(1620);
        let wrappers = [
            "ssh -x", "timeout -x", "docker run -x", "docker compose exec -x", "docker-compose exec -x", "docker exec -x",
            "podman exec -x", "kubectl exec -x",
        ];
        for wrapper in wrappers {
            let (mut line, mut values) = (String::new(), Vec::new());
            while line.len() < 256 * 1024 {
                let v = g.text(ALNUM, 12);
                line.push_str(&format!("# {wrapper} \"mysql -p{v}\" "));
                values.push(v);
            }
            let started = f_b11d_attack_cpu_seconds();
            let out = text_of(&line).0;
            let spent = f_b11d_attack_cpu_seconds() - started;
            assert!(values.iter().all(|v| !out.contains(v.as_str())), "{wrapper:?}");
            assert!(spent < 0.5, "{wrapper:?}: {spent:.3} s of CPU for {} bytes", line.len());
        }
    }

    #[test]
    fn f_b11e1_attack_more_wrapper_words_before_the_program_go() {
        // F-B11e1's attack round, m7: `docker` and `podman` subcommands
        // other than `exec` and `run` before them (`docker container exec`,
        // an alias of `docker exec`; `docker compose run`), `podman run`
        // and `kubectl run … --` put the program after more words. The
        // wrapper forms read the program after any number of words after
        // `docker`, `docker-compose`, `podman`, `kubectl`, `ssh` or
        // `timeout`, after a word that is not a flag or after `--`, so these
        // go too.
        let v = made_up(1623);
        for (input, out) in [
            (format!("docker container exec -it db mysql -uroot -p{v}"), "docker container exec -it db mysql -uroot -p[REDACTED]"),
            (format!("docker container run --rm mysql:8 mysql -h db -p{v}"), "docker container run --rm mysql:8 mysql -h db -p[REDACTED]"),
            (format!("docker compose run --rm db mysql -h db -uroot -p{v} app"), "docker compose run --rm db mysql -h db -uroot -p[REDACTED] app"),
            (format!("docker-compose run db mysqldump -p{v} app > a.sql"), "docker-compose run db mysqldump -p[REDACTED] app > a.sql"),
            (format!("podman run --rm mysql:8 mysql -h db -p{v}"), "podman run --rm mysql:8 mysql -h db -p[REDACTED]"),
            (format!("kubectl run -it --rm client --image=mysql:8 -- mysql -h db -p{v}"), "kubectl run -it --rm client --image=mysql:8 -- mysql -h db -p[REDACTED]"),
            (format!("kubectl -n prod exec -it db-0 -- mysql -uroot -p{v}"), "kubectl -n prod exec -it db-0 -- mysql -uroot -p[REDACTED]"),
            (
                format!("ssh -i k -o A=1 -J j -p 22 -l u host sudo -u mysql mysql -p{v}"),
                "ssh -i k -o A=1 -J j -p 22 -l u host sudo -u mysql mysql -p[REDACTED]",
            ),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("wrapped-mysql-password", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_attack_set_password_for_calls_on_one_long_line_cost_little_cpu() {
        // F-B11e1's attack round, M2: `SET PASSWORD FOR x PASSWORD('…') `
        // again and again on one line. `sql-password`'s account after `FOR`
        // was any run of characters up to an `=` or a `;`, so with neither
        // on the line it kept a search alive to the line's end, and every
        // later `PASSWORD('…')` or `REPLACE` match scanned the rest of the
        // line: about 2.4 s of CPU for 300 KB. Each line of 256 KiB must
        // cost under half a second of this thread's CPU time, and every
        // value must go.
        let g = Gen::new(1621);
        for unit in ["SET PASSWORD FOR x PASSWORD('{v}') ", "SET PASSWORD FOR x IDENTIFIED BY 'a' REPLACE '{v}' "] {
            let (mut line, mut values) = (String::new(), Vec::new());
            while line.len() < 256 * 1024 {
                let v = g.text(ALNUM, 12);
                line.push_str(&unit.replace("{v}", &v));
                values.push(v);
            }
            let started = f_b11d_attack_cpu_seconds();
            let out = text_of(&line).0;
            let spent = f_b11d_attack_cpu_seconds() - started;
            assert!(values.iter().all(|v| !out.contains(v.as_str())), "{unit:?}");
            assert!(spent < 0.5, "{unit:?}: {spent:.3} s of CPU for {} bytes", line.len());
        }
    }

    #[test]
    fn f_b11e1_attack_old_shapes_a_little_longer_cost_what_shorter_ones_do() {
        // F-B11e1's attack round, M3: `regex` 1.13.1 reads a match's groups
        // with its bounded backtracker only when the match is at most
        // 2,097,152 bits / the rule's NFA states long (`regex-automata`
        // 0.4.18, `nfa/thompson/backtrack.rs`), and with the PikeVM, about
        // twice as slow, when it is longer. F-B11e1's first states lowered
        // that length for `secret-assignment` (2,056 states on `main`, 1,020
        // bytes; 2,080, 1,008) and `mysql-password` (311, 6,743; 452,
        // 4,639), so `main`'s shapes in between (a 1 KB JWT in a callback
        // URL, a `mysql -e` with a long query) cost 1.5 to 3.6 times `main`
        // (D-103 allows 1.15). Reading the groups of each line's one match
        // with the rule's own regex, a megabyte of lines whose match is past
        // the first lengths but within `main`'s must cost under 1.3 times
        // a megabyte of shorter matches, per byte: the median of 7 runs of
        // this thread's CPU time; 1.3, not 1.15, for noise, as the slow
        // engine costs twice as much and more here. The whole program's
        // paired times are in the step's Status. A JSON member's match ends
        // before its closing quote.
        let g = Gen::new(1622);
        let rules = compile(RULES).expect("the rules compile");
        let regex = |id: &str| rules.iter().find(|(rule, _)| *rule == id).map(|(_, regex)| regex).expect("listed");
        let lines = |make: &dyn Fn() -> String| (0..).map(|_| make()).scan(0, |size, line| (*size < 1_000_000).then(|| { *size += line.len(); line })).collect::<Vec<_>>();
        let password = |n: usize| lines(&|| format!("password={}", g.text(ALNUM, n - 9)));
        let json = |n: usize| lines(&|| format!("\"password\": \"{}\"", g.text(ALNUM, n - 14)));
        let mysql = |n: usize| {
            lines(&|| {
                let (head, tail) = ("mysql -u root -e \"INSERT INTO t VALUES (", format!(")\" -p{}", g.text(ALNUM, 16)));
                let mut values = String::new();
                while values.len() < n - head.len() - tail.len() {
                    values.push_str(&format!("{},", g.text("123456789", 6)));
                }
                values.truncate(n - head.len() - tail.len());
                format!("{head}{values}{tail}")
            })
        };
        let cost = |id: &str, lines: &[String]| {
            let regex = regex(id);
            let mut runs: Vec<f64> = (0..7)
                .map(|_| {
                    let started = f_b11d_attack_cpu_seconds();
                    for line in lines {
                        assert_eq!(regex.captures(line).map(|caps| caps.get(0).expect("whole").len()), Some(line.trim_end_matches('"').len()), "{id}");
                    }
                    f_b11d_attack_cpu_seconds() - started
                })
                .collect();
            runs.sort_by(f64::total_cmp);
            runs[3] / lines.iter().map(String::len).sum::<usize>() as f64
        };
        for (id, what, short, long) in [
            ("secret-assignment", "password=, 1,000 and 1,013 bytes", password(1_000), password(1_013)),
            ("secret-assignment", "a JSON member, 1,000 and 1,013 bytes", json(1_000), json(1_013)),
            ("mysql-password", "mysql -e, 4,600 and 5,600 bytes", mysql(4_600), mysql(5_600)),
            ("mysql-password", "mysql -e, 4,600 and 6,700 bytes", mysql(4_600), mysql(6_700)),
        ] {
            let ratio = cost(id, &long) / cost(id, &short);
            eprintln!("{id}, {what}: {ratio:.2}");
            assert!(ratio < 1.3, "{id}, {what}: {ratio:.2} times the CPU per byte");
        }
    }

    #[test]
    fn f_b11e1_attack_a_flag_s_expression_or_path_is_not_its_password() {
        // F-B11e1's attack round, m1: a flag whose first argument is not
        // the password lost that argument with a count, so the trace said
        // a secret was removed while it stayed. A value that starts with
        // `(` (a PowerShell subexpression, fish's command substitution) is
        // not taken after a password flag `main` did not read (one dash, `_`
        // or nothing between words, camel case; after `main`'s `--password`
        // it goes, as on `main`: the senior review's major 2) or a shell
        // setting, nor one that starts with `/` after a single-dash flag (dscl's `-passwd
        // user_path [old_password | new_password]`, a record's path). They
        // stay with no count; the password after them stays too, as on
        // `main`. A quoted value, and a two-dash flag's path, still go.
        // Cost: a password that starts with `/` after a single-dash flag
        // stays (`tool -password /…`).
        let v = made_up(1624);
        for input in [
            format!("New-LocalUser -Name app -Password (ConvertTo-SecureString '{v}' -AsPlainText -Force)"),
            format!("dscl . -passwd /Local/Default/app OldPw1x {v}"),
            format!("set -gx DB_PASS (pass show db/{v})"),
            format!("tool -password /{v}"),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
        for (input, out) in [
            (format!("tool --password /{v}"), "tool --password [REDACTED]"),
            (format!("tool -password '({v}'"), "tool -password '[REDACTED]'"),
            (format!("tool -password {v} -host db1"), "tool -password [REDACTED] -host db1"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
        let input = format!("tool --password (get-secret {v})");
        assert_eq!(text_of(&input), (format!("tool --password [REDACTED] {v})"), vec![("secret-assignment", 1)]), "{input:?}");
        // Stated cost: an argument before the password still goes with a
        // count, and the password stays (macOS `networksetup
        // -setpppoepassword service password`).
        let input = format!("networksetup -setpppoepassword Ethernet {v}");
        assert_eq!(text_of(&input), (format!("networksetup -setpppoepassword [REDACTED] {v}"), vec![("secret-assignment", 1)]));
    }

    #[test]
    fn f_b11e1_attack_an_escaped_quote_does_not_end_a_sql_value() {
        // F-B11e1's attack round, m2: MySQL reads `\'` inside a string as a
        // quote unless `NO_BACKSLASH_ESCAPES` is on (MySQL 8.4 manual,
        // section 11.1.1, String Literals), so `sql-password`'s quoted
        // values pass over a backslash and the character after it.
        let v = made_up(1625);
        for (input, out, counts) in [
            (format!("SELECT PASSWORD('ab\\'{v}');"), "SELECT PASSWORD('[REDACTED]');", vec![("sql-password", 1)]),
            (format!("SELECT PASSWORD(\"ab\\\"{v}\");"), "SELECT PASSWORD(\"[REDACTED]\");", vec![("sql-password", 1)]),
            (
                format!("ALTER USER USER() IDENTIFIED BY 'Nn1x' REPLACE 'ab\\'{v}';"),
                "ALTER USER USER() IDENTIFIED BY '[REDACTED]' REPLACE '[REDACTED]';",
                vec![("secret-assignment", 1), ("sql-password", 1)],
            ),
            // `secret-assignment`'s `IDENTIFIED BY` value still ends at the
            // first quote (F-B11a's form, as on `main`): `cd` stays.
            (
                format!("ALTER USER USER() IDENTIFIED BY 'ab\\'cd' REPLACE '{v}';"),
                "ALTER USER USER() IDENTIFIED BY '[REDACTED]'cd' REPLACE '[REDACTED]';",
                vec![("secret-assignment", 1), ("sql-password", 1)],
            ),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), counts), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_attack_the_new_sql_and_dockerfile_forms_go_inside_a_json_string() {
        // F-B11e1's attack round, m3: a Bash result that prints JSON
        // (`kubectl get … -o json`, `docker inspect`, `jq .`) writes a quote
        // as `\"` and a line break as `\n` (RFC 8259 section 7). Like
        // F-B11b's forms, `sql-password` reads a value in `\"…\"`, and
        // `shell-secret-setting` reads `ENV` after a written `\n` as well
        // as at a line's start, its value ending at the next `\n`, `\"` or
        // `"`.
        let v = made_up(1626);
        for (input, out, counts) in [
            (
                format!(r#"{{"q": "SET PASSWORD FOR 'app'@'%' = PASSWORD(\"{v}\")"}}"#),
                r#"{"q": "SET PASSWORD FOR 'app'@'%' = PASSWORD(\"[REDACTED]\")"}"#,
                vec![("sql-password", 1)],
            ),
            (
                format!(r#"{{"q": "ALTER USER USER() IDENTIFIED BY \"Nn1x\" REPLACE \"{v}\""}}"#),
                r#"{"q": "ALTER USER USER() IDENTIFIED BY \"[REDACTED]\" REPLACE \"[REDACTED]\""}"#,
                vec![("secret-assignment", 1), ("sql-password", 1)],
            ),
            (
                format!(r#"{{"dockerfile": "FROM mysql:8\nENV MYSQL_PWD {v}\n"}}"#),
                r#"{"dockerfile": "FROM mysql:8\nENV MYSQL_PWD [REDACTED]\n"}"#,
                vec![("shell-secret-setting", 1)],
            ),
            (
                format!(r#"{{"dockerfile": "FROM app\nENV DB_PASS \"{v}\""}}"#),
                r#"{"dockerfile": "FROM app\nENV DB_PASS \"[REDACTED]\""}"#,
                vec![("shell-secret-setting", 1)],
            ),
            (
                format!(r#"{{"dockerfile": "FROM app\nENV DB_PASS {v}"}}"#),
                r#"{"dockerfile": "FROM app\nENV DB_PASS [REDACTED]"}"#,
                vec![("shell-secret-setting", 1)],
            ),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), counts), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_attack_a_dockerfile_env_value_runs_to_the_line_s_end() {
        // F-B11e1's attack round, m4: the legacy `ENV <key> <value>` form
        // takes the rest of the line as the value (Dockerfile reference:
        // `ENV ONE TWO= THREE=world` sets `ONE` to `"TWO= THREE=world"`).
        // The `$env:`, `setenv` and `set` forms keep one word.
        let v = made_up(1627);
        for (input, out) in [
            (format!("FROM app\nENV DB_PASS correct horse {v}\nRUN make"), "FROM app\nENV DB_PASS [REDACTED]\nRUN make"),
            (format!("ENV MYSQL_PWD {v} x\r\nUSER app"), "ENV MYSQL_PWD [REDACTED]\r\nUSER app"),
            (format!("setenv DB_PASS {v} more"), "setenv DB_PASS [REDACTED] more"),
            (format!("set -gx DB_PASS {v} more"), "set -gx DB_PASS [REDACTED] more"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("shell-secret-setting", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_attack_an_escaped_dollar_is_a_variable_and_stays() {
        // F-B11e1's attack round, m5: in `sh -c "… -p\$VAR"` the outer
        // shell's double quotes turn `\$` back into `$`, and the inner shell
        // reads a variable. `$` is not in the set of symbols a `\` may come
        // before at a bare value's start, so these stay, as on `main`.
        // Cost: a password whose first character is a `$` written `\$`
        // stays too.
        for input in [
            "docker exec db sh -c \"mysqldump -uroot -p\\$MYSQL_ROOT_PASSWORD app\" > a.sql",
            "bash -c \"mysql -uroot -p\\${MYSQL_PWD} -e 'select 1'\"",
            "sh -c \"curl -u admin:\\$TOKEN https://x.test\"",
            "sh -c \"tool --password \\$DB_SECRET\"",
            "sh -c \"aws configure set aws_secret_access_key \\$AWS_SECRET\"",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
        let v = made_up(1628);
        let input = format!("mysql -p\\!{v} app; curl -u admin:\\&{v} https://x.test");
        let out = "mysql -p[REDACTED] app; curl -u admin:[REDACTED] https://x.test".to_string();
        assert_eq!(text_of(&input), (out, vec![("curl-user-password", 1), ("mysql-password", 1)]));
    }

    #[test]
    fn f_b11e1_attack_a_data_folder_after_a_wrapper_is_not_a_program() {
        // F-B11e1's attack round, m6: in the wrapper forms a path before
        // `mysql…` is the program's only when its last folder is `.` or `..`
        // or ends in `bin` (second fix round, item 1), so a data folder
        // (`/var/lib/mysql`) is not one, and `find`'s later `-print`, `-perm`
        // and `-path` keep their letters.
        let v = made_up(1629);
        for input in [
            "ssh db1 find /var/lib/mysql -name '*.ibd' -print".to_string(),
            "timeout 60 find /var/lib/mysql -perm 600 -type f".to_string(),
            "docker run --rm -v data:/var/lib/mysql alpine find /var/lib/mysql -path '*/cache' -prune".to_string(),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
        for (input, out) in [
            (format!("ssh db1 /usr/local/mysql/bin/mysqldump -p{v} app"), "ssh db1 /usr/local/mysql/bin/mysqldump -p[REDACTED] app"),
            (format!("timeout 10 bin/mysql -p{v}"), "timeout 10 bin/mysql -p[REDACTED]"),
            (format!("timeout 10 ./mysql -p{v} app"), "timeout 10 ./mysql -p[REDACTED] app"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("wrapped-mysql-password", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_attack_main_s_docker_exec_and_curl_shapes_a_little_longer_cost_what_shorter_ones_do() {
        // F-B11e1's fix round, after M3: `main`'s `docker exec … mysql …
        // -p…` form moved to `wrapped-mysql-password`, whose 386 NFA states
        // read groups with the bounded backtracker only up to 5,433-byte
        // matches, where `main`'s `mysql-password` (311 states) read them
        // up to 6,743; and `curl-user-password` grew from 309 states (6,786
        // bytes) to 312 (6,721). `main`'s matches in between (a `docker
        // exec` with a long `-e` query, a `curl` with a long header) took
        // the PikeVM: 1 MB of 5,600-byte `docker exec` lines cost 0.17 s of
        // CPU in process against 0.03 s on `main`. As
        // `f_b11e1_attack_old_shapes_a_little_longer_cost_what_shorter_ones_do`
        // does, each line is one match of the rule's own regex, and a
        // megabyte of the longer lines must cost under 1.3 times a megabyte
        // of shorter ones per byte (the median of 7 runs of this thread's
        // CPU time).
        let g = Gen::new(1630);
        let rules = compile(RULES).expect("the rules compile");
        let regex = |id: &str| rules.iter().find(|(rule, _)| *rule == id).map(|(_, regex)| regex).expect("listed");
        let lines = |make: &dyn Fn() -> String| (0..).map(|_| make()).scan(0, |size, line| (*size < 1_000_000).then(|| { *size += line.len(); line })).collect::<Vec<_>>();
        let padded = |n: usize, head: &str, tail: String| {
            let mut middle = String::new();
            while middle.len() < n - head.len() - tail.len() {
                middle.push_str(&format!("{},", g.text("123456789", 6)));
            }
            middle.truncate(n - head.len() - tail.len());
            format!("{head}{middle}{tail}")
        };
        let docker = |n: usize| lines(&|| padded(n, "docker exec db mysql -u root -e \"INSERT INTO t VALUES (", format!(")\" -p{}", g.text(ALNUM, 16))));
        let curl = |n: usize| lines(&|| padded(n, "curl -H \"X-Trace: ", format!("\" -u admin:{} https://x.test", g.text(ALNUM, 16))));
        let cost = |id: &str, lines: &[String]| {
            let regex = regex(id);
            let mut runs: Vec<f64> = (0..7)
                .map(|_| {
                    let started = f_b11d_attack_cpu_seconds();
                    for line in lines {
                        assert_eq!(regex.captures(line).map(|caps| caps.get(0).expect("whole").len()), Some(line.trim_end_matches(" https://x.test").len()), "{id}");
                    }
                    f_b11d_attack_cpu_seconds() - started
                })
                .collect();
            runs.sort_by(f64::total_cmp);
            runs[3] / lines.iter().map(String::len).sum::<usize>() as f64
        };
        for (id, what, short, long) in [
            ("wrapped-mysql-password", "docker exec, 4,600 and 5,600 bytes", docker(4_600), docker(5_600)),
            ("wrapped-mysql-password", "docker exec, 4,600 and 6,700 bytes", docker(4_600), docker(6_700)),
            ("curl-user-password", "curl, 6,000 and 6,770 bytes", curl(6_000), curl(6_770)),
        ] {
            let ratio = cost(id, &long) / cost(id, &short);
            eprintln!("{id}, {what}: {ratio:.2}");
            assert!(ratio < 1.3, "{id}, {what}: {ratio:.2} times the CPU per byte");
        }
    }

    #[test]
    fn f_b11e1_round_2_a_program_in_this_or_a_parent_folder_after_a_wrapper() {
        // F-B11e1's second fix round, item 1: `main`'s `docker|podman|kubectl
        // exec` form took a program at any path, so `docker exec db ./mysql
        // -p…` lost its value on `main`, and kept it once m6 asked a path's
        // last folder to be `bin/`. A path whose last folder is `.` or `..`
        // (or ends in `bin`) is a program's, in every wrapper form; m6's data
        // folders still are not.
        let v = made_up(1631);
        for (input, out) in [
            (format!("docker exec db ./mysql -uroot -p{v} app"), "docker exec db ./mysql -uroot -p[REDACTED] app"),
            (format!("kubectl exec -it db-0 -- ./mysql -uroot -p{v}"), "kubectl exec -it db-0 -- ./mysql -uroot -p[REDACTED]"),
            (format!("ssh db1 ./mysqldump -uroot -p{v} app"), "ssh db1 ./mysqldump -uroot -p[REDACTED] app"),
            (format!("podman exec db ../mysql -p{v}"), "podman exec db ../mysql -p[REDACTED]"),
            (format!("timeout 10 ../../mysql -p{v} app"), "timeout 10 ../../mysql -p[REDACTED] app"),
            (format!("docker-compose exec db ./bin/mysql -p{v}"), "docker-compose exec db ./bin/mysql -p[REDACTED]"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("wrapped-mysql-password", 1)]), "{input:?}");
        }
        for input in [
            "ssh db1 find /var/lib/mysql -name '*.ibd' -print",
            "timeout 60 find /var/lib/mysql -perm 600 -type f",
            "docker run --rm -v data:/var/lib/mysql alpine find /var/lib/mysql -path '*/cache' -prune",
            "ssh db1 find ./data/mysql -name '*.ibd' -print",
            "ssh build gcc -I/usr/include/mysql main.c -pthread",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_2_fish_s_set_that_sets_no_value_takes_none() {
        // F-B11e1's second fix round, item 3: fish's `set` with `-e` or
        // `--erase`, `-q` or `--query`, `-S` or `--show`, or `-n` or
        // `--names` erases, tests or shows the names after it and sets no
        // value (https://fishshell.com/docs/current/cmds/set.html, read live
        // 2026-12-31), so the word after a `_PASS` name there is another
        // name, kept, and nothing counts. Its other flags still set one.
        let v = made_up(1632);
        for input in [
            "set -e DB_PASS DB_USER",
            "set --erase DB_PASS DB_USER",
            "set -q DB_PASS DB_USER",
            "set --query DB_PASS DB_USER",
            "set -S DB_PASS DB_USER",
            "set --show DB_PASS DB_USER",
            "set -n DB_PASS DB_USER",
            "set --names DB_PASS DB_USER",
            "set -ge DB_PASS DB_USER",
            "set -g -e MYSQL_PWD DB_USER",
            "set -qx DB_PASS DB_USER",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
        for (input, out) in [
            (format!("set -gx DB_PASS {v}"), "set -gx DB_PASS [REDACTED]"),
            (format!("set --global --export DB_PASS {v}"), "set --global --export DB_PASS [REDACTED]"),
            (format!("set -U MYSQL_PWD {v}"), "set -U MYSQL_PWD [REDACTED]"),
            (format!("set -a DB_PASS {v}"), "set -a DB_PASS [REDACTED]"),
            (format!("set --no-event -l DB_PASS {v}"), "set --no-event -l DB_PASS [REDACTED]"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("shell-secret-setting", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_2_an_element_named_with_a_long_s_loses_its_text() {
        // F-B11e1's second fix round, item 2: `main` read an XML element's
        // name in Unicode letter case, where `ſ` (U+017F) folds to `s`, so
        // `<ſecret>…</ſecret>` lost its text there; since M3 the branch
        // reads that name in ASCII letter case, for speed, and kept it. `ſ`
        // may stand for an `s` of `secret`, `password` or `passwd` again.
        // Pinned so a change shows: `ſ` in the other listed words and the
        // Kelvin sign `K` (U+212A) for `k` still keep the text.
        let v = made_up(1633);
        for (input, out) in [
            (format!("<ſecret>{v}</ſecret>"), "<ſecret>[REDACTED]</ſecret>"),
            (format!("<client_ſecret>{v}</client_ſecret>"), "<client_ſecret>[REDACTED]</client_ſecret>"),
            (format!("<paſſword>{v}</paſſword>"), "<paſſword>[REDACTED]</paſſword>"),
            (format!("<db_paſswd>{v}</db_paſswd>"), "<db_paſswd>[REDACTED]</db_paſswd>"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
        for input in [format!("<paſſphrase>{v}</paſſphrase>"), format!("<api_\u{212a}ey>{v}</api_\u{212a}ey>")] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_3_main_s_exec_form_takes_a_program_at_any_path() {
        // F-B11e1's senior review, major 1: `main`'s `docker|podman|kubectl
        // exec` form took a program at any path, a folder outside ASCII
        // included, and `exec -it mysql -p…` with no container word; since
        // m6 asked a path's last folder to end in `bin` or be `.` or `..`,
        // the branch kept those values. That form takes any path again; the
        // new wrappers (`ssh`, `timeout`, `docker run`, the compose forms,
        // `docker container exec`) keep m6's rule, so a data folder there is
        // still not a program.
        let v = made_up(1634);
        for (input, out) in [
            (format!("docker exec db /opt/mysql-8/mysql -uroot -p{v} app"), "docker exec db /opt/mysql-8/mysql -uroot -p[REDACTED] app"),
            (format!("kubectl exec -it db-0 -- /opt/bitnami/mysql/mysql -uroot -p{v}"), "kubectl exec -it db-0 -- /opt/bitnami/mysql/mysql -uroot -p[REDACTED]"),
            (format!("docker exec db $HOME/mysql -p{v}"), "docker exec db $HOME/mysql -p[REDACTED]"),
            (format!("docker exec -it mysql -p{v}"), "docker exec -it mysql -p[REDACTED]"),
            (format!("docker exec -it db /usr/local/mysql/mysql -p{v}"), "docker exec -it db /usr/local/mysql/mysql -p[REDACTED]"),
            (format!("podman exec db /srv/mysql -p{v}"), "podman exec db /srv/mysql -p[REDACTED]"),
            (format!("docker exec db tools/mysql -p{v}"), "docker exec db tools/mysql -p[REDACTED]"),
            (format!("docker exec db /mysql -p{v}"), "docker exec db /mysql -p[REDACTED]"),
            (format!("docker exec db /opt/\u{e9}t\u{e9}/mysql -p{v}"), "docker exec db /opt/\u{e9}t\u{e9}/mysql -p[REDACTED]"),
            (format!("sudo docker exec -u 0 db /opt/mysql/bin/../mysql -p{v}"), "sudo docker exec -u 0 db /opt/mysql/bin/../mysql -p[REDACTED]"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("wrapped-mysql-password", 1)]), "{input:?}");
        }
        for input in [
            "docker compose exec db find /var/lib/mysql -name '*.ibd' -print",
            "docker-compose exec db find /var/lib/mysql -perm 600",
            "docker container exec db find /var/lib/mysql -path '*/cache' -prune",
            "podman run --rm img find /var/lib/mysql -print",
        ] {
            assert_eq!(text_of(input), (input.to_string(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_3_main_s_password_flag_takes_a_value_that_starts_with_a_paren() {
        // F-B11e1's senior review, major 2: `main` removed a bare value that
        // starts with `(` after `--password` and after `--<words>-password`
        // joined by `-`, in any letter case; since m1 the branch kept it as a
        // PowerShell expression after every password flag. m1's rule applies
        // to the flags `main` did not read (one dash, `_` or nothing between
        // words, camel case) only.
        let v = made_up(1635);
        for (input, out) in [
            (format!("mysqladmin --password ({v} status"), "mysqladmin --password [REDACTED] status"),
            (format!("mysql --password ({v}"), "mysql --password [REDACTED]"),
            (format!("tool --password ({v}x)"), "tool --password [REDACTED]"),
            (format!("tool --db-password (x{v}"), "tool --db-password [REDACTED]"),
            (format!("TOOL --DB-PASSWORD ({v}"), "TOOL --DB-PASSWORD [REDACTED]"),
            (format!("x=\"--password ({v}\""), "x=\"--password [REDACTED]\""),
            (format!("run(--passwd ({v}"), "run(--passwd [REDACTED]"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
        for input in [
            format!("Set-Thing -Password (ConvertTo-SecureString {v})"),
            format!("tool --db_password ({v}"),
            format!("tool --adminPassword ({v}"),
            format!("tool --dbpassword ({v}"),
            format!("tool -passwd ({v}"),
        ] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_3_a_powershell_setting_with_no_space_is_counted_once() {
        // F-B11e1's senior review, minor 4: `$env:DB_PASS=<value>` with no
        // space around `=` was taken by `main`'s `_PASS=` form of
        // `secret-assignment` and again by `shell-secret-setting`, so its
        // lines cost two rules' work (1.24 times `main`'s CPU) and counted
        // twice. `shell-secret-setting`'s `$env:` form now needs a space or
        // tab before or after `=`; with none the value is `main`'s alone.
        let v = made_up(1636);
        for (input, out) in [
            (format!("$env:DB_PASS={v}"), "$env:DB_PASS=[REDACTED]"),
            (format!("$env:DB_PASS=\"{v}\""), "$env:DB_PASS=\"[REDACTED]\""),
            (format!("$Env:MYSQL_PWD='{v}'"), "$Env:MYSQL_PWD='[REDACTED]'"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
        for (input, out) in [
            (format!("$env:DB_PASS = {v}"), "$env:DB_PASS = [REDACTED]"),
            (format!("$env:DB_PASS =\"{v}\""), "$env:DB_PASS =\"[REDACTED]\""),
            (format!("$env:DB_PASS= '{v}'"), "$env:DB_PASS= '[REDACTED]'"),
            (format!("$env:MYSQL_PWD\t=\t{v}"), "$env:MYSQL_PWD\t=\t[REDACTED]"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("shell-secret-setting", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_3_main_s_exec_form_at_a_path_costs_what_a_bare_program_does() {
        // F-B11e1's third fix round: with `main`'s `docker exec` form back
        // at any path, a run of words read each word whole before the
        // program after it was tried, so a path word (`/opt/mysql-8/mysql`)
        // sent the bounded backtracker over the rest of a long line before
        // it came back for the `/` inside the word: 1 MB of 5,600-byte
        // `docker exec db /opt/mysql-8/mysql … -p…` lines cost 0.09 s of
        // CPU in process against 0.04 s on `main` and with a bare `mysql`
        // (1.15 times `main` for the whole program, at D-103's limit). As
        // `f_b11e1_attack_main_s_docker_exec_and_curl_shapes_a_little_longer_cost_what_shorter_ones_do`
        // does, each line is one match of the rule's own regex, and a
        // megabyte of the path's lines must cost under 1.3 times a megabyte
        // of the bare program's lines of the same length, per byte (the
        // median of 7 runs of this thread's CPU time).
        let g = Gen::new(1637);
        let rules = compile(RULES).expect("the rules compile");
        let regex = rules.iter().find(|(rule, _)| *rule == "wrapped-mysql-password").map(|(_, regex)| regex).expect("listed");
        let lines = |make: &dyn Fn() -> String| (0..).map(|_| make()).scan(0, |size, line| (*size < 1_000_000).then(|| { *size += line.len(); line })).collect::<Vec<_>>();
        let docker = |n: usize, program: &str| {
            lines(&|| {
                let (head, tail) = (format!("docker exec db {program} -u root -e \"INSERT INTO t VALUES ("), format!(")\" -p{}", g.text(ALNUM, 16)));
                let mut values = String::new();
                while values.len() < n - head.len() - tail.len() {
                    values.push_str(&format!("{},", g.text("123456789", 6)));
                }
                values.truncate(n - head.len() - tail.len());
                format!("{head}{values}{tail}")
            })
        };
        let cost = |lines: &[String]| {
            let mut runs: Vec<f64> = (0..7)
                .map(|_| {
                    let started = f_b11d_attack_cpu_seconds();
                    for line in lines {
                        assert_eq!(regex.captures(line).map(|caps| caps.get(0).expect("whole").len()), Some(line.len()));
                    }
                    f_b11d_attack_cpu_seconds() - started
                })
                .collect();
            runs.sort_by(f64::total_cmp);
            runs[3] / lines.iter().map(String::len).sum::<usize>() as f64
        };
        for n in [5_600, 6_700] {
            for path in ["/opt/mysql-8/mysql", "/usr/local/mysql/bin/mysql"] {
                let ratio = cost(&docker(n, path)) / cost(&docker(n, "mysql"));
                eprintln!("{path}, {n} bytes: {ratio:.2}");
                assert!(ratio < 1.3, "{path}, {n} bytes: {ratio:.2} times the CPU per byte");
            }
        }
    }

    #[test]
    fn f_b11e1_round_4_two_blanks_before_main_s_exec_program_hide_no_value() {
        // F-B11e1's senior review r2, finding A: in `main`'s `docker|podman|
        // kubectl exec` form, two blanks or tabs before the program let the
        // run of words take the first blank with its word and read the
        // program as one more word, so the match went on to a later
        // `mysql…` or `mariadb…` word with a later `-p` and the value
        // stayed. `main`'s form takes every blank before the program; the
        // value goes, as on `main`, and the later decoy is left as `main`
        // leaves it.
        let v = made_up(1638);
        let one = vec![("wrapped-mysql-password", 1)];
        for (input, out, counts) in [
            (format!("docker exec db  mysql -p{v} --datadir /var/lib/mysql -perm"), "docker exec db  mysql -p[REDACTED] --datadir /var/lib/mysql -perm", one.clone()),
            (format!("docker exec db  mysql -uroot -p{v} -e 'source /srv/x' /opt/mysql -pXX"), "docker exec db  mysql -uroot -p[REDACTED] -e 'source /srv/x' /opt/mysql -pXX", one.clone()),
            (format!("docker exec -it db  mysqldump -uroot -p{v} app > /backup/mysql -print"), "docker exec -it db  mysqldump -uroot -p[REDACTED] app > /backup/mysql -p[REDACTED]", vec![("mysql-password", 1), ("wrapped-mysql-password", 1)]),
            (format!("kubectl exec -it db-0 --  mysql -p{v} -e x /srv/mysql -pX"), "kubectl exec -it db-0 --  mysql -p[REDACTED] -e x /srv/mysql -pX", one.clone()),
            (format!("docker exec db  mysql -p{v} then mysqladmin -pK"), "docker exec db  mysql -p[REDACTED] then mysqladmin -pK", one.clone()),
            (format!("docker exec  mysql -p{v}/mariadb -pK"), "docker exec  mysql -p[REDACTED] -pK", one.clone()),
            (format!("podman exec db \t mysql -p{v} -e x /srv/mysql -pX"), "podman exec db \t mysql -p[REDACTED] -e x /srv/mysql -pX", one.clone()),
            (format!("docker exec db\t\tmysql -p{v} -e x /srv/mysql -pX"), "docker exec db\t\tmysql -p[REDACTED] -e x /srv/mysql -pX", one.clone()),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), counts), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_4_main_s_flag_words_may_hold_a_long_s_or_the_kelvin_sign() {
        // F-B11e1's senior review r2, finding B: `main` reads its
        // `--<words>-password` flag under `(?i)`, so a word's `[a-z0-9]`
        // also takes `ſ` (U+017F) and the Kelvin sign (U+212A), the only
        // two characters outside ASCII it takes (checked over every
        // character with `regex` 1.13.1). The check for a flag `main` read,
        // after which a value that starts with `(` goes, took ASCII words
        // only, so these kept their value. Flags `main` did not read keep
        // it, as on `main`.
        let v = made_up(1639);
        for (input, out) in [
            (format!("tool --\u{17f}ome-password ({v}"), "tool --\u{17f}ome-password [REDACTED]"),
            (format!("tool --db-\u{17f}ecret-password ({v}"), "tool --db-\u{17f}ecret-password [REDACTED]"),
            (format!("tool --\u{212a}ube-password ({v}"), "tool --\u{212a}ube-password [REDACTED]"),
            (format!("tool --\u{212a}ey-passwd ({v}"), "tool --\u{212a}ey-passwd [REDACTED]"),
            (format!("TOOL --\u{17f}OME-PASSWORD ({v}"), "TOOL --\u{17f}OME-PASSWORD [REDACTED]"),
            (format!("tool --\u{212a}ube-db-password ({v}x)"), "tool --\u{212a}ube-db-password [REDACTED]"),
            (format!("tool --\u{17f}-password ({v}"), "tool --\u{17f}-password [REDACTED]"),
            (format!("x=\"--\u{212a}ey-password ({v}"), "x=\"--\u{212a}ey-password [REDACTED]"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
        for input in [format!("tool --\u{17f}ome_password ({v}"), format!("tool -\u{17f}ome-password ({v}"), format!("tool --no-password ({v}")] {
            assert_eq!(text_of(&input), (input.clone(), vec![]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_4_a_separator_after_a_new_flag_spelling_is_not_its_value() {
        // F-B11e1's senior review r2, finding D: after the flag spellings
        // F-B11e1 added (one dash, words joined by `_` or by nothing, camel
        // case) and a blank, a separator (`:`, `:=`, `?=`, `+=`) was taken
        // as the flag's whole value, so `main`'s name form, which removed
        // the value after it, could not read the line. A lone separator is
        // not the flag's value; the name form reads it, as on `main`.
        // After `main`'s own `--password` form the separator still goes,
        // as on `main`.
        let v = made_up(1640);
        for (input, out) in [
            (format!("x -password : '{v}'"), "x -password : '[REDACTED]'"),
            (format!("x -password : {v}"), "x -password : [REDACTED]"),
            (format!("x -db-password :\"{v}\""), "x -db-password :\"[REDACTED]\""),
            (format!("x --db_password : \"{v}\""), "x --db_password : \"[REDACTED]\""),
            (format!("x --adminPassword :'{v}'"), "x --adminPassword :'[REDACTED]'"),
            (format!("x --dbpassword : \"{v}\""), "x --dbpassword : \"[REDACTED]\""),
            (format!("  -adminPassword : \"{v}\""), "  -adminPassword : \"[REDACTED]\""),
            (format!("x -password := '{v}'"), "x -password := '[REDACTED]'"),
            (format!("x -password ?= '{v}'"), "x -password ?= '[REDACTED]'"),
            (format!("x -password += '{v}'"), "x -password += '[REDACTED]'"),
            (format!("x -password :\t'{v}'"), "x -password :\t'[REDACTED]'"),
            (format!("x -password := {v}"), "x -password := [REDACTED]"),
            (format!("x -Password : \\\"{v}\\\""), "x -Password : \\\"[REDACTED]\\\""),
            (format!("x --password : \"{v}\""), &format!("x --password [REDACTED] \"{v}\"")),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_4_a_first_value_main_did_not_take_hides_no_later_password() {
        // F-B11e1's senior review r2, finding C: a value glued to `-p`, or
        // after curl's `user:`, may start with `-`, `=`, or a `\` before a
        // punctuation mark since F-B11e1's first build, and `main`'s may
        // not. Taking such a first value ended the match there, and the
        // next search starts inside it, past the program, so a later
        // password in the same command, which `main` removes, stayed. Both
        // go now, each counted.
        let v = made_up(1641);
        for (input, out, rule) in [
            (format!("mysql -p-x -p{v}"), "mysql -p[REDACTED] -p[REDACTED]", "mysql-password"),
            (format!("mysql -p=x -p{v}"), "mysql -p[REDACTED] -p[REDACTED]", "mysql-password"),
            (format!("mysql -p\\!x -p{v}"), "mysql -p[REDACTED] -p[REDACTED]", "mysql-password"),
            (format!("mysql -p- -p{v}"), "mysql -p[REDACTED] -p[REDACTED]", "mysql-password"),
            (format!("mysql -p== -p{v}"), "mysql -p[REDACTED] -p[REDACTED]", "mysql-password"),
            (format!("mysql -p-x -h db -p'{v}'"), "mysql -p[REDACTED] -h db -p'[REDACTED]'", "mysql-password"),
            (format!("mysql -p-x -p=y -p{v} app"), "mysql -p[REDACTED] -p=y -p[REDACTED] app", "mysql-password"),
            (format!("docker exec db mysql -p-x -p{v}"), "docker exec db mysql -p[REDACTED] -p[REDACTED]", "wrapped-mysql-password"),
            (format!("ssh db1 mysql -p=x -uroot -p\"{v}\""), "ssh db1 mysql -p[REDACTED] -uroot -p\"[REDACTED]\"", "wrapped-mysql-password"),
            (format!("curl -u a:-x -u b:{v}"), "curl -u a:[REDACTED] -u b:[REDACTED]", "curl-user-password"),
            (format!("curl -u a:=x -u b:{v}"), "curl -u a:[REDACTED] -u b:[REDACTED]", "curl-user-password"),
            (format!("curl -u a:\\!x --user b:'{v}' https://x.test"), "curl -u a:[REDACTED] --user b:'[REDACTED]' https://x.test", "curl-user-password"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![(rule, 2)]), "{input:?}");
        }
    }

    #[test]
    fn f_b11e1_round_4_each_first_value_variant_differs_from_its_rule_only_in_the_start() {
        // `first_value_variant` replaces a rule's first value character
        // with `main`'s by text; a pattern that no longer holds the string
        // once would leave the variant equal to the rule, and finding C's
        // later password would stay without a test failing elsewhere.
        for (id, new, old) in super::FIRST_VALUE_STARTS {
            let pattern = RULES.iter().find(|rule| rule.id == id).expect("listed").pattern;
            assert_eq!(pattern.matches(new).count(), 1, "{id}");
            let variant = super::first_value_variant(id).expect("compiles");
            assert_eq!(variant.as_str(), pattern.replacen(new, old, 1), "{id}");
            assert_ne!(variant.as_str(), pattern, "{id}");
        }
        assert!(super::first_value_variant("secret-assignment").is_none());
    }

    #[test]
    fn f_b11e1_round_4_a_separator_is_not_the_value_of_a_flag_with_a_long_s_or_before_an_escaped_quote() {
        // F-B11e1's fourth fix round, the second grammar sweep's mutation
        // mode, finding D's other shapes: a flag word that holds `ſ` or the
        // Kelvin sign, which `main`'s name form reads under `(?i)` as `s`
        // and `k` (`-paſſword := '…'`), and a separator glued to an escaped
        // quote (`--db_password :=\"…\"`, the value read was `:=\`). In
        // both the separator was taken as the flag's value, and the
        // password `main` removed stayed.
        let v = made_up(1642);
        for (input, out) in [
            (format!("tool --db_password\t :\\\"{v}\\\" x"), "tool --db_password\t :\\\"[REDACTED]\\\" x"),
            (format!("tool -pa\u{17f}\u{17f}word := {v} st"), "tool -pa\u{17f}\u{17f}word := [REDACTED] st"),
            (format!("(--dbpa\u{17f}sword :\t'{v}' s"), "(--dbpa\u{17f}sword :\t'[REDACTED]' s"),
            (format!("a\u{e9} --adminPas\u{17f}word : \\\"{v}\\\""), "a\u{e9} --adminPas\u{17f}word : \\\"[REDACTED]\\\""),
            (format!("a\u{e9} -pas\u{17f}word ?=  '{v}' -"), "a\u{e9} -pas\u{17f}word ?=  '[REDACTED]' -"),
            (format!("tool --\u{212a}ube-dbpa\u{17f}sword ?= \\\"{v}\\\" "), "tool --\u{212a}ube-dbpa\u{17f}sword ?= \\\"[REDACTED]\\\" "),
            (format!("(tool --db_password :=\\\"{v}\\\")"), "(tool --db_password :=\\\"[REDACTED]\\\")"),
            (format!("tool -Pa\u{17f}sword :\t{v} -h"), "tool -Pa\u{17f}sword :\t[REDACTED] -h"),
            (format!("x=\"--\u{212a}ey-db_pas\u{17f}word\t:\t\"{v}\" -"), "x=\"--\u{212a}ey-db_pas\u{17f}word\t:\t\"[REDACTED]\" -"),
            (format!("mysqladmin -db-pas\u{17f}word : '{v}' -"), "mysqladmin -db-pas\u{17f}word : '[REDACTED]' -"),
        ] {
            assert_eq!(text_of(&input), (out.to_string(), vec![("secret-assignment", 1)]), "{input:?}");
        }
        let input = format!("mysqladmin -pas\u{17f}word\t:\t\\\"{v}\\\" ");
        let out = "mysqladmin -p[REDACTED]\t:\t\\\"[REDACTED]\\\" ".to_string();
        assert_eq!(text_of(&input), (out, vec![("secret-assignment", 1), ("mysql-password", 1)]), "{input:?}");
        // `main`'s own form reads a flag whose word holds `ſ` as it reads
        // `--password`: the separator goes, as on `main`.
        let input = format!("tool --pa\u{17f}\u{17f}word : \"{v}\"");
        assert_eq!(text_of(&input), (format!("tool --pa\u{17f}\u{17f}word [REDACTED] \"{v}\""), vec![("secret-assignment", 1)]));
        let input = format!("tool --db-pa\u{17f}\u{17f}word ({v}");
        assert_eq!(text_of(&input), ("tool --db-pa\u{17f}\u{17f}word [REDACTED]".to_string(), vec![("secret-assignment", 1)]));
    }

    #[test]
    fn f_b11e1_round_4_a_first_value_that_starts_with_a_unicode_space_hides_no_later_password() {
        // F-B11e1's fourth fix round, the second grammar sweep's pair mode:
        // `wrapped-mysql-password`'s bare value ends at an ASCII space only,
        // so it may start with another Unicode space (`-p` and a no-break
        // space), which `main`'s `\s` did not take; as in finding C, taking
        // it hid a later password of the same command that `main` removed.
        let v = made_up(1643);
        for (input, out) in [
            (format!("docker exec db mysql -p\u{a0}x -p{v}"), "docker exec db mysql -p[REDACTED] -p[REDACTED]".to_string()),
            (format!("docker exec -it db mysql -p\u{2003}x -h db -p'{v}' app"), "docker exec -it db mysql -p[REDACTED] -h db -p'[REDACTED]' app".to_string()),
            (format!("ssh db1 mysql -p\u{3000}x -p\"{v}\""), "ssh db1 mysql -p[REDACTED] -p\"[REDACTED]\"".to_string()),
            (
                format!("sudo docker exec -it $HOME/bin/mysql.exe -p\u{a0}x --defaults-file=/etc/my.cnf -p{v} < dump.sql"),
                "sudo docker exec -it $HOME/bin/mysql.exe -p[REDACTED] --defaults-file=/etc/my.cnf -p[REDACTED] < dump.sql".to_string(),
            ),
            (format!("kubectl exec db -- mariadb -p\u{2028}x -p{v}"), "kubectl exec db -- mariadb -p[REDACTED] -p[REDACTED]".to_string()),
        ] {
            assert_eq!(text_of(&input), (out, vec![("wrapped-mysql-password", 2)]), "{input:?}");
        }
    }
}
