# Proteus backlog

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)


<a id="proteus-stable-qualification"></a>
## PROTEUS-STABLE-QUALIFICATION — proteus stable-release qualification [patch] — todo
- priority: verification; milestone: M-elastic-contracts; basis: `1ab9ef7492c7`.
- Outcome: Close the post-publication evidence for elastic validity and derived moduli. Follow the [release scope](docs/adr/0003-release-scope-1-0.md) and [milestone exits](backlog/milestones.md). Planning targets for `proteus-mat` are 0.3.1, then 0.4.0 only for additive material contracts, then 1.0.0. Verification alone can advance the current version.
- Representative manifest `proteus-mat 0.3.0`. Target 1.0.0.
- [ ] [patch] Replay PRO-ELASTIC-VALIDITY-RANGE and PRO-ELASTIC-DERIVED-RANGE using the exact-rational reference at the zero-bulk boundary, adjacent values, subnormals and true overflow.
- [ ] [patch] Attach independent review and measured time, peak stack and memory for the guard on the selected revision. Exercise it through an Ares constitutive calculation.
- [ ] [major] Complete the thermophysical law examples and elastic contract gates, then freeze the documented rejection behavior and validate the published material package.
- [ ] [patch] **0.3.1.** Check derived moduli against the rational oracle at the zero-bulk boundary, its neighbors and overflow. [Source and baseline](gap_audit.md#incremental-release-baseline).
- [ ] [minor] **0.4.0 only for additive material contracts.** Verify the property and elastic milestones against the reconciled package in Ares. Compare recovered stress with the constitutive reference and record units, bounds and rejection behavior.
- [ ] [major] Block 1.0 until every critical feature is fully implemented through the supported product path. Map each critical requirement, including thermophysical properties, isotropic conversions and invalid-material rejection, to implementation and passing acceptance evidence on the release candidate. Any missing implementation or required result keeps this item open.
- [ ] [major] **1.0.0-beta.1 → 1.0.0-rc.1 → 1.0.0.** Freeze the supported surface at beta. The downstream material caller reproduces thermophysical and elastic values using the same released package and feature graph. Repeat the applicable exits on the exact RC before stable promotion. Attach exact-revision evidence for the local exits and this member’s [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json).

- [x] [patch] Verify the published proteus-mat 0.3.0 source and run a downstream value test. [Archive and consumer evidence](gap_audit.md#incremental-release-baseline).

This board records provider-owned work. Cross-repository adoption remains in
the Atlas board.

<a id="PRO-ELASTIC-VALIDITY-RANGE"></a>
## PRO-ELASTIC-VALIDITY-RANGE — Exact-sign bulk validity [patch]

- Status: blocked; priority: correctness; milestone: M-elastic-contracts; needs: none.
- basis: `d23144bb`. Merged in [#87](https://github.com/ryancinsight/proteus/pull/87) on 2026-10-17.
- Outcome: bulk validity uses the exact sign of `3lambda+2mu` by native FMA, with no widened
  arithmetic, saturation or tolerance (baseline `1681e9a` accepted exact `K<0` after `2mu`
  overflowed). Detail: `docs/verification/elastic-range.md`.
- Scope: `src/elastic/`, `tests/elastic/`.
- Acceptance oracle: exact-rational domain oracle at the zero-bulk boundary and its neighbours,
  rounded-two-thirds and subnormal cases, both scalar guards.
- Next step, post-publication acceptance of 0.1.1 (packaged from `0d9931c5`, the #87 merge; none
  recorded as discharged in the tree): source/package/CI gates, independent exact-head review,
  performance/resource and lifecycle acceptance. Re-open trigger: that packet is recorded at the
  exact head. A failure is remedied by a yank plus a forward version.

<a id="PRO-ELASTIC-DERIVED-RANGE"></a>
## PRO-ELASTIC-DERIVED-RANGE — Representable derived moduli [patch]

- Status: blocked; priority: correctness; milestone: M-elastic-contracts; needs: none.
- basis: `d23144bb`. Merged in [#87](https://github.com/ryancinsight/proteus/pull/87) on 2026-10-17.
- Outcome: derived E/nu/K/M are finite whenever the exact result fits the native scalar; true
  overflow keeps IEEE infinity; the Lame pair and public API are unchanged.
- Scope: `src/elastic/`, `tests/elastic/`; `docs/verification/elastic-range.md`, `elastic-guard.md`.
- Acceptance oracle: exact-rational oracle (78,163 pairs incl. 27,594 review inputs; 336 + 305
  fixtures): no domain/classification mismatch, E/nu/K within one ULP, exact M rounding.
- Next step, post-publication acceptance of 0.1.1 (packaged from `0d9931c5`, the #87 merge, guard
  integration included; looked up 2026-11-14T01:13Z). Re-open trigger: (1) and (2) recorded at the
  exact head. (1) Renewed review of the guard integration (prior review does not approve it);
  (2) performance/resource acceptance incl. peak stack/RSS; (3) lifecycle: Iris #80's denied-read
  hold and all protected holds stay. A failure is remedied by a yank plus a forward version.

<a id="PRO-DOC-011"></a>
## PRO-DOC-011 — Pin what Kwavers, CFDrs and Helios retain [patch]

- **Status:** todo; **priority:** verification; **milestone:** M-thermophysical-laws; **needs:** none.
- **basis:** `3d83811cd39a24a423317f0d2921dd01d6d85c22`. **Class:** [docs] [patch]; effort S. Prior attempt: `refs/pull/128/head`.
- **Outcome:** at every occurrence of "<name> retains" in `docs/book/stack_position.md` and `README.md`, each clause is linked, with visible text and on or right after the clause words, to that clause's own evidence file at the revision below: acoustic attenuation to `power_law.rs`, optical response to `optical.rs`, perfusion to `bioheat.rs`, fluid rheology to `casson.rs`, photon interaction to `compton.rs`, CT calibration to `ct_calibration.rs`. "Flow closure" is not bound by this item: neither file defines the term, and its meaning is a separate question.
- **Scope:** `docs/book/stack_position.md:25-27`, `README.md:25-27`. Non-goals: editing consumer repositories; Kwavers adoption of the Proteus diffusivity.
- **Read at the basis:** neither sentence carries a URL, and no other page of `README.md` or `docs/book` says "retains" of these repositories. Evidence read at the pinned revision. Kwavers `34fa3f47ae07e28d433b10a22c746f2c982e042e`: `crates/kwavers-medium/src/absorption/power_law.rs` (`PowerLawAbsorption`), `crates/kwavers-medium/src/optical.rs` (`MediumOpticalProperties`), `crates/kwavers-physics/src/thermal/diffusion/bioheat.rs:76-81` (perfusion source). CFDrs `b76f00a72132087e6805516cac1b5c4a7c7e2ae3`: `crates/cfd-core/src/physics/fluid/non_newtonian/casson.rs`. Helios `ea487343c0ada745402dec54e195d1a28f5acd30`: `crates/helios-physics/src/compton.rs`, `crates/helios-physics/src/ct_calibration.rs`. Kwavers also computes k/(rho*c) itself outside tests (`crates/kwavers-medium/src/properties/material.rs:217`, `.../heterogeneous/tissue/implementation/thermal.rs:31`, `.../homogeneous/implementation/traits_physical.rs:111`, `crates/kwavers-solver/src/multiphysics/monolithic/config/physics.rs:63`), which the sentence does not claim and no link may imply.
- **Acceptance oracle:** with mdbook 0.5.4 and `RP() { python -I -c "import sys,re,xml.etree.ElementTree as E;r=E.fromstring('<r>'+re.sub(r'<(img|br|hr|input|wbr|col|source)\b([^>]*?)/?>',r'<\1\2/>',re.search(r'<main>(.*)</main>',open(sys.argv[1],encoding='utf-8').read(),re.S).group(1))+'</r>');B=('p','li','td','th','dd','dt','div','blockquote','h1','h2','h3','h4','h5','h6');T=lambda e:[e.text or '']+[x for c in e for x in ([' '] if c.tag in B else [c] if c.tag=='a' else T(c))+[c.tail or '']];S=lambda e:' '.join(''.join(x if isinstance(x,str) else '\ue000'+''.join(x.itertext()) for x in T(e)).split());A=lambda e:[x for x in T(e) if not isinstance(x,str)];Q={'kwavers':('34fa3f47ae07e28d433b10a22c746f2c982e042e',{'acoustic attenuation':r'crates/kwavers-medium/src/absorption/power_law\.rs','optical response':r'crates/kwavers-medium/src/optical\.rs','perfusion':r'crates/kwavers-physics/src/thermal/diffusion/bioheat\.rs'}),'cfdrs':('b76f00a72132087e6805516cac1b5c4a7c7e2ae3',{'fluid rheology':r'crates/cfd-core/src/physics/fluid/non_newtonian/casson\.rs'}),'helios':('ea487343c0ada745402dec54e195d1a28f5acd30',{'photon interaction':r'crates/helios-physics/src/compton\.rs','CT calibration':r'crates/helios-physics/src/ct_calibration\.rs'})};Z=lambda s:[(n,p,s.lower().find(p.lower(),m.start())) for n in Q for m in re.finditer(r'\b'+n+' retains',s,re.I) for p in list(Q[n][1])+(['flow closure'] if n=='cfdrs' else [])];O=lambda e,n:(lambda s,a:(lambda M,f:all(q>=0 and any(q-1<=M[k]<min([z-1 for z in sorted(y[2] for y in f) if z>q]+[len(s)]+[q+x.start() for x in [re.search(r'[.!?](?:\s|$)',s[q:])] if x]) and ' '.join(''.join(a[k].itertext()).split()) and re.fullmatch(r'https://github\.com/ryancinsight/'+n+'/blob/'+Q[n][0]+'/'+Q[n][1][p]+r'(#L\d+(-L\d+)?)?',a[k].get('href',''),re.I) for k in range(len(a))) for m,p,q in f if m==n and p in Q[n][1]))([i for i,c in enumerate(s) if c=='\ue000'],Z(s)))(S(e),A(e));D=lambda n:[e for e in r.iter() if e.tag in B and re.search(r'\b'+n+' retains',S(e),re.I)];C=lambda n,t:len(re.findall(r'\b'+n+' retains',t,re.I));F=sorted(n for n in Q if not (D(n) and all(O(e,n) for e in D(n)) and C(n,' '.join(''.join(r.itertext()).split()))==sum(C(n,S(e)) for e in r.iter() if e.tag in B)));print('PASS' if not F else ['FAIL']+F)" "$1"; }`, `RB() ( D=$(mktemp -d); trap 'python -I -c "import shutil,sys; shutil.rmtree(sys.argv[1])" $D' EXIT; git archive $1 | tar -x -C $D; mdbook build $D/docs/book -d $D/o >/dev/null 2>&1 && RP $D/o/stack_position.html )`, `RD() ( D=$(mktemp -d); trap 'python -I -c "import shutil,sys; shutil.rmtree(sys.argv[1])" $D' EXIT; git show $1:README.md > $D/README.md; printf '# S\n\n[R](README.md)\n' > $D/SUMMARY.md; printf '[book]\nsrc = "."\n' > $D/book.toml; mdbook build $D -d $D/o >/dev/null 2>&1 && RP $D/o/index.html )`: `RB <rev>` (the chapter) and `RD <rev>` (the README as a one-chapter book) each print `PASS`, otherwise `['FAIL', ...]` naming each failing repository. A repository passes when it has at least one rendered block holding "<name> retains", every occurrence of that text on the page lies in a block the program reads, and for every occurrence each clause phrase after it is bound: an anchor with visible text lies from the phrase (an anchor wrapping the phrase counts) to the next clause phrase or the end of its sentence ("flow closure" counts as a phrase), with `href` `https://github.com/ryancinsight/<repo>/blob/<full SHA above>/<that clause's path>` and an optional `#L<n>` or `#L<n>-L<m>`. Links swapped between clauses, or listed after the last clause or its sentence, fail. Both programs remove their temporary directory on exit. At the basis both print `['FAIL', 'cfdrs', 'helios', 'kwavers']`.
- **Rejected (run), both files unless noted:** links swapped within Kwavers (three pairs), within Helios or within CFDrs, across repositories, or with the clause words linked; the rheology link moved onto "flow closure"; links listed after the last clause or after the sentence; a pinned sentence followed by the unpinned original in one block, or the reverse, or followed by a restated unpinned clause; the original left unpinned beside a paragraph that holds every pin; a pinned sentence beside a second unpinned "Kwavers retains" paragraph; an unpinned copy in a code fence; `README.md` or `lib.rs` pins; one clause unpinned; one repository pinned; links in a comment, in code spans or in a nameless paragraph; empty link text; "keeps" for "retains"; a branch name, a zero SHA or another commit for the SHA; the wrong repository name; an `http` URL; `tree/` instead of `blob/`; the sentence deleted; README pinned with the chapter unpinned (`RB` only); links in a nested sub-bullet beneath the unpinned original (`RB` only). Accepted (run): the intended links with or without a "flow closure" link, a "flow closure" link into `cavitation.rs`, three bullets or paragraphs, two pinned sentences in one block, the clause words themselves linked, an extra link, line fragments, the repository name as link text, "KWAVERS retains", the clauses reordered with links following them.
- **Not caught (run), judged by hand:** a clause whose prose is false while its links are right; a link label that names another file while the `href` is right; zero-width link text; line fragments (any `#L` range passes); the "flow closure" link, or its absence; "keeps" in the original with a pinned "retains" paragraph that repeats every clause phrase. Not read: CSS-hidden text and other pages of the book.
- **Next step:** pin each clause in both files with the links above, on or directly after the clause words and keeping the word "retains"; run `RB` and `RD`.

<a id="PROTEUS-RELEASE-MATRIX"></a>
## PROTEUS-RELEASE-MATRIX — proteus-mat 0.3.0 release feature and API matrix [major] — todo
- priority: verification; milestone: M-elastic-contracts; basis: `9bb6e29`.
- Outcome: Complete the release feature and API matrix for the published `proteus-mat 0.3.0`. The two provider lines this item inherits are done and evidenced: the published Aequitas 0.5 and Eunomia 0.12.1 identities are selected, and the published archive plus a fresh registry consumer were verified against the released provider graph after the downstream revisions merged. Only the matrix itself is open.
- Scope: `docs/`, `src/`, `tests/`.
- Acceptance oracle: every critical feature in the published 0.3.0 surface maps to an implemented API and a passing acceptance test on the released package; the matrix names the file and test for each.
- Next step: enumerate the matrix against [the incremental release baseline](gap_audit.md#incremental-release-baseline) and close each missing row.

<a id="PRO-DOC-012"></a>
## PRO-DOC-012 — Define "flow closure" in the stack chapter and README [patch]

- **Status:** todo; **priority:** verification; **milestone:** M-thermophysical-laws; **needs:** PRO-DOC-011.
- **basis:** `3d83811cd39a24a423317f0d2921dd01d6d85c22`. **Class:** [docs] [patch]; effort S. Prior attempts: `refs/pull/130/head`, `refs/pull/133/head`. Waits for PRO-DOC-011 only because both edit the same lines. `CC` reads the two files at a revision, never the board, and passes with or without that item's links.
- **Outcome:** `README.md` and `docs/book/stack_position.md` each state what CFDrs retains as one block under the heading `## CFDrs closure families`: three rows, one per family, each with one pinned link into a CFDrs file of that family (fluid rheology to `casson.rs`, turbulence closure to `turbulence/constants.rs`, cavitation closure to `cfd-3d/src/cavitation.rs`). The undefined term "flow closure" is deleted, and outside the block each file keeps its words, apart from PRO-DOC-011's six pinned links. The family set is this item's grouping, from the evidence below, and a veto point; reading the term as rheology alone shrinks the rows to `casson.rs`, which revises the item and the program's three pairs.
- **Scope:** `README.md:25-27` and `docs/book/stack_position.md:25-27`, plus one new block in each. Non-goals: editing CFDrs; the evidence files of the other clauses.
- **Question:** what does "CFDrs retains fluid rheology and flow closure" cover? Neither file defines it. The wording is CFDrs's own: `CHANGELOG.md:1219-1220` at CFDrs `b76f00a72132087e6805516cac1b5c4a7c7e2ae3` reads "CFDrs retains rheology and flow closure while the shared thermophysical law has one Atlas owner", beside the change that moved `alpha = k / (rho c_p)` to Proteus. Grouping chosen here, beside rheology: turbulence closure (`crates/cfd-2d/README.md:22`, "Turbulence closures live in `physics::turbulence`") and cavitation closure (`crates/cfd-3d/src/cavitation.rs:1`, "Public cavitation closures for three-dimensional flow."). `crates/cfd-2d/src/lib.rs:129-130` also says "Turbulence and transport closures"; the grouping reads transport as part of turbulence, which is a reading, and a transport row would revise the program's pairs. This is a veto point.
- **Read at the basis:** "closure" (case-insensitive) occurs in 43 `.rs` files under `crates/` there, many of them Rust closures. A search of CFDrs's `*.md` files and `//!`/`///` lines for "<word> closure(s)" gives turbulence (LES, RANS, second-moment, Smagorinsky, WALE; `crates/cfd-2d/src/physics/turbulence/constants.rs` holds model constants), cavitation (Rayleigh-Plesset and Eulerian-Eulerian, `crates/cfd-3d/src/cavitation.rs:32,143`), transport (`lib.rs:129-130`) and a Zou-He lattice-Boltzmann boundary closure (`crates/cfd-2d/src/solvers/lbm/boundary.rs:29`) that the grouping leaves out, so more than one reading is supported. Read: the matching lines and `docs/book/turbulence_multiphase.md:10-22`; the files behind the other hits are unread.
- **Method:** the three files at that revision (`casson.rs`, `turbulence/constants.rs`, `cavitation.rs`), the doc lines above and the search above. The commit behind the changelog entry is unread; a different reading changes only the program's three (path, name) pairs and the three rows.
- **Acceptance oracle:** with `CF` set to a CFDrs checkout that holds `b76f00a72132087e6805516cac1b5c4a7c7e2ae3` (here `CF=D:/atlas/repos/CFDrs`) and `CC() { git show $1:$2 | python -I -c "import sys,re,os,subprocess as P;t=sys.stdin.buffer.read().decode('utf-8').replace('\r\n','\n');f=sys.argv[1];G='3d83811cd39a24a423317f0d2921dd01d6d85c22';S='b76f00a72132087e6805516cac1b5c4a7c7e2ae3';b=P.run(['git','show',G+':'+f],capture_output=True).stdout.decode('utf-8').replace('\r\n','\n');R={'crates/cfd-core/src/physics/fluid/non_newtonian/casson.rs':'fluid rheology','crates/cfd-2d/src/physics/turbulence/constants.rs':'turbulence closure','crates/cfd-3d/src/cavitation.rs':'cavitation closure'};Q=[('kwavers','34fa3f47ae07e28d433b10a22c746f2c982e042e','crates/kwavers-medium/src/absorption/power_law.rs'),('kwavers','34fa3f47ae07e28d433b10a22c746f2c982e042e','crates/kwavers-medium/src/optical.rs'),('kwavers','34fa3f47ae07e28d433b10a22c746f2c982e042e','crates/kwavers-physics/src/thermal/diffusion/bioheat.rs'),('cfdrs',S,'crates/cfd-core/src/physics/fluid/non_newtonian/casson.rs'),('helios','ea487343c0ada745402dec54e195d1a28f5acd30','crates/helios-physics/src/compton.rs'),('helios','ea487343c0ada745402dec54e195d1a28f5acd30','crates/helios-physics/src/ct_calibration.rs')];K={('https://github.com/ryancinsight/%s/blob/%s/%s'%x).lower():x[2].split('/')[-1] for x in Q};L=[l.rstrip() for l in t.split('\n')];H=[i for i,l in enumerate(L) if re.fullmatch(r'#{2,4} CFDrs closure families',l)];i=H[0] if len(H)==1 else len(L);j=min([k for k in range(i+1,len(L)) if re.match(r'#{1,6} ',L[k])]+[len(L)]);M=[re.fullmatch(r'- ([a-z ]+) \(\[([a-z_0-9]+\.rs)\]\(https://github\.com/ryancinsight/CFDrs/blob/'+S+r'/(crates/[a-z_0-9/-]+\.rs)(?:#L[0-9]+(?:-L[0-9]+)?)?\)\)',l) for l in L[i+1:j] if l.strip()];p=[(m[3],m[1],m[2]) for m in M if m];E={k:v for k,v in os.environ.items() if not k.startswith('GIT_')};a=len(H)==1;c=a and len(M)>0 and all(M);d=c and len(p)==3 and {x[0]:x[1] for x in p}==R and all(x[2]==x[0].split('/')[-1] for x in p);e=d and all(P.run(['git','-C',os.environ['CF'],'cat-file','-e',S+':'+x[0]],env=E).returncode==0 for x in p);W=lambda s:re.sub(r'[ \t\n]+',' ',s).strip();U=lambda m:'' if K.get(re.sub(r'#L[0-9]+(-L[0-9]+)?\Z','',m[2]).lower())==m[1] else m[0];N=lambda s:W(re.sub(r'\[([^\[\]]+)\]\([^()\s]*\)',r'\1',re.sub(r' ?\(\[([^\[\]]*)\]\(([^()\s]*)\)\)',U,W(s.replace(chr(96),'')))));B=W(b.replace(chr(96),''));g=B.count(' and flow closure')==1 and N('\n'.join(L[:i]+L[j:]))==N(B.replace(' and flow closure',''));r=all([a,c,d,e,g]);print('PASS' if r else ['FAIL',[a,c,d,e,g]]);sys.exit(not r)" $2; }`, run from a proteus checkout that holds `<rev>` and `3d83811cd39a24a423317f0d2921dd01d6d85c22`: `CC <rev> README.md` and `CC <rev> docs/book/stack_position.md` each print `PASS` and exit 0, otherwise print `['FAIL', [a, b, c, d, e]]` and exit 1. It parses structure and reads no prose for meaning. (a) One heading line `## CFDrs closure families` (level 2 to 4), trailing blanks ignored. (b) Every non-blank line from it to the next heading or the end is a row `- <name> ([<file>.rs](https://github.com/ryancinsight/CFDrs/blob/<that SHA>/<path>))`, with an optional `#L` range, trailing blanks ignored and no indentation. (c) The rows are exactly three, with (path, name) equal to (`crates/cfd-core/src/physics/fluid/non_newtonian/casson.rs`, `fluid rheology`), (`crates/cfd-2d/src/physics/turbulence/constants.rs`, `turbulence closure`) and (`crates/cfd-3d/src/cavitation.rs`, `cavitation closure`), and each link text is its path's file name. (d) Each path exists at that CFDrs revision (`git cat-file -e`). (e) Outside the block the file equals its text at `3d83811cd39a24a423317f0d2921dd01d6d85c22` with " and flow closure" deleted, compared as follows on both sides: backticks are dropped; each run of spaces, tabs and newlines becomes one space, so line layout outside the block cannot change check (e); each ` ([<file>.rs](<href>))` that is one of PRO-DOC-011's six pinned links (that item's href and SHA, optional `#L` range, case-insensitive, label equal to the file name) is removed; every other `[text](url)` becomes `text`, with its URL dropped and an empty `[](url)` left in place. So a word added, changed or moved outside the block fails, whatever it says about CFDrs, except the six pinned links (which may sit anywhere, any number of times) and the URL of a link on existing words. At the basis both files print `['FAIL', [False, False, False, False, False]]` and exit 1.
- **Accepted and rejected (run):** over 125 revisions edited alike in both files, each printed the same for both (PASS and exit 0, or FAIL and exit 1). PASS: a correct delivery written on one line, wrapped at 78 columns with links starting lines, or with each link on its own line; the term dropped before 011's links land; 011's phrase-as-link-text layout; backticked file-name labels; `#L` ranges; mixed-case owner and repository in the pinned hrefs; the block at the end of the file, before the next heading or before the title; rows reordered; blank lines between rows; trailing blanks on the heading and rows; a level-3 heading; CRLF line endings; doubled spaces and tabs; a pinned link repeated or moved; a link on existing words with another URL. FAIL: the basis; 011's links with the term kept; the term dropped with no block; a block with the term kept; 25 insertions, each on one line and wrapped, in the next clause, the next sentence, after the paragraph or as a prefix or tail ("closures", "retains", "keeps", "And several others.", "and flow", `flow_closure`, and the term spelled with a non-breaking, soft, zero-width or ASCII hyphen); extra file links with a label or href outside the six pairs (`and_several_others.rs`, `flow_closure.rs`, the constants and cavitation links on "fluid rheology", a casson label on another URL); an empty link, a no-break space, a zero-width space, an image, link title text, an HTML comment, an autolink, a span with a title; a missing, repeated, swapped, extra or vague row; wrong link text, a misspelt or other path, a zero SHA, `http`, `tree/`, a lowercase `cfdrs` repository, a `*` bullet, extra words in a row, a reference-style link, a bare link; text after the last row; two blocks; the heading `## What CFDrs retains`, level 1 or 5; an indented block; a block in a code fence. Against a copy of the program whose basis is a commit that carries 011's links wrapped at 78 columns, so that the wrapped term spans a line break, 65 of those revisions printed the same classes.
- **Not caught (run):** that turbulence and cavitation closures are what CFDrs means by "flow closure" (the grouping above), or that each linked file implements its family beyond existing at that revision; where the six pinned links sit and how often they repeat outside the block (011's `RB` and `RD` read placement), the URL of a link on existing words, and where the block sits in the file; wording in other files and other pages of the book; rendering (a block in a fence or another list is read as text). Fails closed on purpose: any unrelated edit to either file between the basis and delivery (re-validate the basis first; the re-based copy judged 65 cases alike), a parenthesised link outside the block whose label is not a file name or whose href is not one of the six, a pinned link written without parentheses, an indented or otherwise different row, and a later fourth family (the program names exactly three).
- **Next step:** in both files add the block and delete " and flow closure", keeping 011's links as ` ([<file>.rs](url))` or as the phrase's own link text; record the grouping in the delivering PR; run `CC` on both files, then `RB` and `RD`.

<a id="PRO-DOC-009"></a>
## PRO-DOC-009 — Link the user manual and a first example from the entry points [patch]

- **Status:** todo; **priority:** verification; **milestone:** M-thermophysical-laws; **needs:** none.
- **basis:** `3d83811cd39a24a423317f0d2921dd01d6d85c22`. **Class:** [docs] [patch]; effort S.
- **Outcome:** the README (the crates.io page) renders links to the manual root and to the Constant Material example, by absolute Pages URL, and the book index renders links to `validated_properties.md` and `examples/constant_material.md`. Manual root and example page answer HTTP 200 (curl, 2026-11-28).
- **Scope:** `README.md`, `docs/book/README.md`. Source work: the commit at `refs/pull/127/head` adds a README manual line and a book "Start here" list and merges cleanly onto the basis; it names no example in the README. `examples/constant_material.rs` exists and `.github/workflows/ci.yml:55` runs it.
- **Acceptance oracle:** with mdbook 0.5.4 (pulldown-cmark) and `A() { python -I -c "import sys,re,xml.etree.ElementTree as E; r=E.fromstring('<r>'+re.sub(r'<(img|br|hr|input|wbr|col|source)\b([^>]*?)/?>',r'<\1\2/>',re.search(r'<main>(.*)</main>',open(sys.argv[1],encoding='utf-8').read(),re.S).group(1))+'</r>'); H=[a.get('href') for a in r.iter('a') if a.find('img') is None and ''.join(a.itertext()).strip()]; print([H.count(t) for t in sys.argv[2:]])" "$@"; }`, `R() { E=$(mktemp -d); git show $1:README.md > $E/README.md; printf '# S\n\n[R](README.md)\n' > $E/SUMMARY.md; printf '[book]\nsrc = "."\n' > $E/book.toml; mdbook build $E -d $E/o >/dev/null 2>&1 && A $E/o/index.html "${@:2}"; }`, `K() { D=$(mktemp -d); git archive $1 | tar -x -C $D; mdbook build $D/docs/book -d $D/o >/dev/null 2>&1 && A $D/o/index.html "${@:2}"; }`: `R <rev> https://ryancinsight.github.io/proteus/ https://ryancinsight.github.io/proteus/examples/constant_material.html` and `K <rev> validated_properties.html examples/constant_material.html` each print `[n, m]` with n and m 1 or more. The counts are of rendered `<a href>` elements inside `<main>` with that exact href and visible text, image anchors excluded. At the basis both print `[0, 0]`.
- **Rejected (run):** README: the rescued commit alone (`[1, 0]`); the example URL in a comment, code span, double-backtick span, backtick, tilde or nested fence, indented block, `title` attribute, `div`, `pre`, `script` or `textarea` block, an `<a>` without `href`, escaped brackets, empty link text, a bare URL, an `http` URL or a path typo (`[1, 0]` each); relative links (`[0, 0]`). Book index: the `examples/` prefix missing, the example commented out or in a code span (`[1, 0]`); the validated link in a tilde fence, `div` or indented block (`[0, 1]`). Accepted (run): reference-style, titled, angle-bracket, list, table, heading and raw-HTML anchors. Not tested: CSS-hidden anchors and zero-width link text pass (`[1, 1]`), and mdbook-only syntax is not excluded; a `./` prefix, a `#fragment` or a GitHub-only bare-URL autolink is rejected though it renders.
- **Next step:** fetch `pull/127/head`, port its commit, add the example link to the README line, run the oracle.

## Gap-audit 2026-08-20 items

Filed by the Atlas gap audit at `944eed05` from static evidence only; each
item cites its evidence in `gap_audit.md`. All are unclaimed.

<a id="PRO-PROV-002"></a>
### PRO-PROV-002 — Cite and bound every named isotropic solid

- **Outcome:** each `NamedIsotropicSolid` entry carries a resolvable citation
  with a table locator and an encoded temperature validity domain.
- **Scope:** `src/elastic/catalog.rs`, `tests/elastic/catalog.rs`, any future
  named material. Non-goals: PRO-VOCAB-003; arithmetic-oracle fixtures.
- **Acceptance oracle:** Rustdoc beside each catalog constant names source and
  table locator; a value test per entry asserts the cited value and an
  out-of-domain request returns a typed error; carbon steel names its source
  grade or is removed; the domain encoding is recorded in a design note first.
- **Status:** todo; **priority:** verification; **milestone:** M-elastic-contracts; **needs:** none;
  **basis:** `d23144bb`.
- **Risk/change class:** [verification] [patch], [minor] if the domain is a public accessor; effort L.
- **Next step:** design note for the domain encoding.

<a id="PRO-SEMVER-006"></a>
### PRO-SEMVER-006 — Close the public enums for forward compatibility

- **Status:** todo; **priority:** tightening; **milestone:** M-thermophysical-laws; **needs:** none.
- **basis:** `d23144bb`. **Class:** [arch] [major]; effort S. The planned 0.2.0 admits the break
  (0.1.x to 0.2.0 is incompatible under Cargo's leftmost-nonzero rule).
- **Outcome:** adding a property family or coefficient order is not a breaking change for consumers.
- **Scope:** `#[non_exhaustive]` on `PropertyKind`, `PropertyConstraint` (`src/property/error.rs:5,16`),
  `CoefficientOrder` and `TemperatureRole` (`src/constitutive/temperature/error.rs:7,16`).
  Non-goals: the already non-exhaustive `TemperatureLawError` and `TemperatureValidity`.
- **Acceptance oracle:** all six public enums carry the attribute; in-repo matches compile;
  `cargo-semver-checks` classifies the change as major.
- **Next step:** add the attribute to the four enums, fix in-repo matches, run the SemVer gate.

<a id="PRO-SEAL-009"></a>
### PRO-SEAL-009 — Record or lift the response-set seal

- **Status:** todo; **priority:** tightening; **milestone:** M-thermophysical-laws; **needs:** none.
- **basis:** `d23144bb`. **Class:** [arch] [patch]; effort S.
- **Outcome:** the closure of `ThermophysicalResponseSet` is a recorded decision, not an
  undocumented seal.
- **Scope:** `src/constitutive/temperature/law.rs:12-14,68-71` and ADR 0002.
- **Acceptance oracle:** ADR 0002 gains a dated revision note stating that the set-level seam is
  sealed and that consumer variation enters through the unsealed `TemperatureResponse` trait; or
  the seal is lifted so a correlated or tabulated response set can be supplied downstream.
- **Next step:** write the ADR 0002 revision note unless a consumer needs a tabulated set.

<a id="PRO-VOCAB-003"></a>
### PRO-VOCAB-003 — Decide whether Proteus owns a named-material vocabulary

- **Status:** todo; **priority:** tightening; **milestone:** M-thermophysical-laws; **needs:** none.
- **basis:** `d23144bb`. **Class:** [arch] [minor]; effort L. Informs PRO-PROV-002.
- **Outcome:** an ADR records, with a recommended option, whether the provider owns canonical
  material identity (a validated `MaterialId`-class newtype, optionally a cited catalog) or
  identity stays a consumer-supplied string.
- **Scope:** a new ADR (next free number; 0003 is the release-scope ADR) and, if ownership is
  accepted, `src/material/`. Non-goals: acoustic/optical/rheology families (consumer-owned, ADR 0001).
- **Acceptance oracle:** the ADR is indexed in `docs/adr/README.md` and states the decision against
  the bare `Cow<'name, str>` identity (`src/material/model.rs:10`) and the "material-identity
  vocabulary" stack role; if ownership is accepted, a typed constructor rejects invalid
  identifiers with a value-semantic test.
- **Next step:** draft the ADR (Proposed) with the recommended option.
