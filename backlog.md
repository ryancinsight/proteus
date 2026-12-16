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

<a id="PROTEUS-RELEASE-MATRIX"></a>
## PROTEUS-RELEASE-MATRIX — proteus-mat 0.3.0 release feature and API matrix [major] — todo
- priority: verification; milestone: M-elastic-contracts; basis: `9bb6e29`.
- Outcome: Complete the release feature and API matrix for the published `proteus-mat 0.3.0`. The two provider lines this item inherits are done and evidenced: the published Aequitas 0.5 and Eunomia 0.12.1 identities are selected, and the published archive plus a fresh registry consumer were verified against the released provider graph after the downstream revisions merged. Only the matrix itself is open.
- Scope: `docs/`, `src/`, `tests/`.
- Acceptance oracle: every critical feature in the published 0.3.0 surface maps to an implemented API and a passing acceptance test on the released package; the matrix names the file and test for each.
- Next step: enumerate the matrix against [the incremental release baseline](gap_audit.md#incremental-release-baseline) and close each missing row.

<a id="PRO-GATE-013"></a>
## PRO-GATE-013 — Add one CI aggregate check that fails drafts [patch]

- **Status:** todo; **priority:** verification; **milestone:** M-thermophysical-laws; **needs:** none.
- **basis:** `a1d7ad1d9334a4823eb2e1099959978be87d3a73`. **Class:** [ci] [patch]; effort S.
- **Outcome:** `.github/workflows/ci.yml` has one job with `if: always()` that `needs:` every other job and exits 1 on a draft pull request and on a failed or cancelled job, and `on.pull_request.types` lists `opened`, `synchronize`, `reopened` and `ready_for_review`, so one named check stands for `ci.yml` and a draft never reads as passing.
- **Scope:** `.github/workflows/ci.yml`, then the `main` branch protection's required contexts. Non-goals: skipping heavy jobs on drafts, a changed-path job, the contents of the two Atlas reusable workflows, and the jobs of the other workflows (`book-pages.yml`, `rust-release.yml`, `adr-index.yml`), which a job in `ci.yml` cannot `needs:`.
- **Read at the basis:** `ci.yml` has the jobs `lockfile`, `verify`, `msrv`, `semver` and `supply-chain`, no job-level `if:` and `pull_request` with no `types`, so every job runs on a draft. Protection requires four contexts and none is an aggregate: `Lockfile integrity / Lockfile integrity`, `MSRV`, `supply-chain`, `verify` (`gh api repos/ryancinsight/proteus/branches/main/protection/required_status_checks`, looked up 2026-12-04). Rule: one required aggregate that fails drafts and any failed or cancelled job (engineering_gates, workflow hygiene). Of the 25 stack members with a `ci.yml` at their local `origin/main` (not re-fetched), 3 pass the oracle (tyche, prometheus, ritk), 5 have a job that reads `needs.<job>.result` and fail it (CFDrs, coeus, kwavers, metis, mnemosyne) and 17, proteus among them, have none.
- **Acceptance oracle:** `GATE() { git show $1:.github/workflows/ci.yml | python -I -c "import sys,yaml;w=yaml.load(sys.stdin.read(),Loader=yaml.BaseLoader);J=w['jobs'];A=[k for k,v in J.items() if ''.join(v.get('if','').split())=='always()' and set([v['needs']] if isinstance(v.get('needs'),str) else v.get('needs',[]))==set(J)-{k}];T=w['on']['pull_request'];t=T.get('types',[]) if isinstance(T,dict) else [];s=J[A[0]].get('steps',[]) if len(A)==1 else [];u=lambda x:str([x.get('if',''),x.get('run',''),x.get('env',{})]);r=[len(A)==1,{'opened','synchronize','reopened','ready_for_review'}<=set(t),any('github.event.pull_request.draft' in u(x) and 'exit 1' in x.get('run','') for x in s),any('exit 1' in x.get('run','') and ('needs.*.result' in u(x) or 'toJSON(needs)' in u(x) or all('needs.'+j+'.result' in u(x) for j in set(J)-set(A))) and ('success' in u(x) or ('failure' in u(x) and 'cancelled' in u(x))) for x in s)];print('PASS' if all(r) else ['FAIL',r]);sys.exit(not all(r))"; }`; `GATE <rev>` prints PASS and exits 0 (run from a proteus checkout that holds `<rev>`; needs Python with PyYAML, and `MSYS_NO_PATHCONV=1` in Git Bash), otherwise prints `['FAIL', [one, two, three, four]]` and exits 1. (one) exactly one job has `if: always()` and `needs:` all the others; (two) `pull_request.types` holds the four names; (three) one step of that job reads `github.event.pull_request.draft` and runs `exit 1`; (four) one step runs `exit 1` and reads either every other job's result, `needs.*.result` or `toJSON(needs)`, with `success` or both `failure` and `cancelled`. Only a step's `if`, `run` and `env` are read, never its name or a comment.
- **Accepted and rejected (run):** the basis prints `['FAIL', [False, False, False, False]]`. PASS: a job in the form of tyche's, prometheus's and ritk's aggregates, and one with `if: contains(needs.*.result, 'failure') || contains(needs.*.result, 'cancelled')`. FAIL: `needs: [verify]` alone; no `if: always()`; `pull_request` with no `types`; `types: [ready_for_review]` alone; no draft step; a draft step that only echoes; a failure step that only echoes; no `cancelled` test; the rules only in a comment. Of the members, CFDrs, coeus, kwavers, metis and mnemosyne print FAIL.
- **Not caught:** that the steps behave as written (GitHub evaluates them), that the protection change landed, and an aggregate whose rules sit outside its steps' `if`, `run` and `env`.
- **Next step:** add the job in the form of tyche's `CI aggregate` and the `types` list; once it has run on a pull request, replace the four required contexts with its name (merge-mechanics grant, `gh api`).

<a id="PRO-DOC-014"></a>
## PRO-DOC-014 — Link a turbulence model in the CFDrs closure rows [patch]

- **Status:** todo; **priority:** verification; **milestone:** M-thermophysical-laws; **needs:** none.
- **basis:** `a1d7ad1d9334a4823eb2e1099959978be87d3a73`. **Class:** [docs] [patch]; effort S.
- **Outcome:** in `README.md` and `docs/book/stack_position.md` the `turbulence closure` row of the `CFDrs closure families` block links a CFDrs file that implements a turbulence model, not `turbulence/constants.rs`, and both files carry the same row; the other two rows, the row count and all text outside the block stay as at the base.
- **Read at the basis:** the row links `crates/cfd-2d/src/physics/turbulence/constants.rs` at CFDrs `b76f00a72132087e6805516cac1b5c4a7c7e2ae3`, whose header is `//! Turbulence model constants` and which holds coefficients (`C_MU`, `SST_*`, `SA_CB1`), not a closure model. At that pin `impl ... TurbulenceModel<T> for` is in `k_epsilon/model.rs:218`, `k_omega_sst/model.rs:104`, `reynolds_stress/transport/mod.rs:187` and `spalart_allmaras/solver.rs:143`, and `impl LESTurbulenceModel for` in `des/les.rs:8` and `les_smagorinsky/model.rs:448` (all under `crates/cfd-2d/src/physics/turbulence/`).
- **Transport (a reading and a veto point):** the block has no transport row. `crates/cfd-2d/src/lib.rs:129-130` says "Turbulence and transport closures" inside a proof sketch about non-negative eddy viscosity and scalar diffusivity, and no module or type there is named a transport closure. A transport row revises the three-row block and this oracle.
- **Scope:** the one row in each file (`README.md:44`, `docs/book/stack_position.md:77` at the basis). Non-goals: CFDrs files, the other two rows, the wording around the block.
- **Acceptance oracle:** with `CF` set to a CFDrs checkout that holds `b76f00a72132087e6805516cac1b5c4a7c7e2ae3` (here `CF=D:/atlas/repos/CFDrs`), `CLOSURE() { python -I -c "import sys,re,os,subprocess as P;r=sys.argv[1];S='b76f00a72132087e6805516cac1b5c4a7c7e2ae3';B=sys.argv[2];E={k:v for k,v in os.environ.items() if not k.startswith('GIT_')};g=lambda v,f:P.run(['git','show',v+':'+f],capture_output=True).stdout.decode('utf-8').replace('\r\n','\n');W=lambda s:re.sub(r'\s+',' ',s).strip();H=re.compile(r'#{2,4} (?:\x60CFDrs\x60|CFDrs) closure families');R=re.compile(r'- ([a-z ]+) \(\[([a-z_0-9]+\.rs)\]\(https://github\.com/ryancinsight/CFDrs/blob/'+S+r'/(crates/[a-z_0-9/-]+\.rs)\)\)');T=re.compile(r'impl(?:<[^>]*>)? (?:[a-z_]+::)*(?:LES)?TurbulenceModel(?:<[^>]*>)? for ');F={'fluid rheology':'crates/cfd-core/src/physics/fluid/non_newtonian/casson.rs','cavitation closure':'crates/cfd-3d/src/cavitation.rs'};X=lambda t:[(len(h)==1,[R.fullmatch(l) for l in L[s+1:e] if l.strip()],W('\n'.join(L[:s]+L[e:]))) for L in [[l.rstrip() for l in t.split('\n')]] for h in [[k for k,l in enumerate(L) if H.fullmatch(l)]] for s in [h[0] if len(h)==1 else len(L)] for e in [min([k for k in range(s+1,len(L)) if re.match(r'#{1,6} ',L[k])]+[len(L)])]][0];C=lambda p:P.run(['git','-C',os.environ['CF'],'show',S+':'+p],capture_output=True,env=E).stdout.decode('utf-8','replace');V=[(x,y,[q.groups() for q in x[1] if q]) for f in ['README.md','docs/book/stack_position.md'] for x in [X(g(r,f))] for y in [X(g(B,f))]];Z=[[x[0],len(m)==3 and all(x[1]),len(m)==3 and all(x[1]) and {a:c for a,b,c in m}.keys()=={'fluid rheology','turbulence closure','cavitation closure'} and all({a:c for a,b,c in m}[k]==v for k,v in F.items()) and all(b==c.split('/')[-1] for a,b,c in m),x[2]==y[2]] for x,y,m in V];D=[all(C(c)!='' for a,b,c in m) and T.search(C({a:c for a,b,c in m}.get('turbulence closure','')) or '') is not None for x,y,m in V];k=all(all(z) for z in Z) and all(D) and V[0][2]==V[1][2] and len(V[0][2])==3;print('PASS' if k else ['FAIL',Z,D,V[0][2]==V[1][2]]);sys.exit(not k)" $1 $2; }`; `CLOSURE <rev> <base>` (`<base>` is the fetched default branch the change lands on) prints PASS and exits 0, otherwise prints `['FAIL', [[a, b, c, e], [a, b, c, e]], [d, d], same]` for README then chapter and exits 1. (a) one heading `## CFDrs closure families` (level 2 to 4, `CFDrs` plain or in backticks); (b) every non-blank line under it to the next heading is a row `- <name> ([<file>.rs](https://github.com/ryancinsight/CFDrs/blob/b76f00a72132087e6805516cac1b5c4a7c7e2ae3/<path>))`, exactly three; (c) the names are `fluid rheology`, `turbulence closure` and `cavitation closure`, the first and last link `casson.rs` and `cavitation.rs` at their basis paths, and each label is its path's file name; (e) text outside the block equals the same text at `<base>`, whitespace-folded; (d) every path exists at the pin in `CF` and the turbulence path holds an `impl ... TurbulenceModel ... for` or `impl ... LESTurbulenceModel for`; `same`: the two files carry the same rows.
- **Accepted and rejected (run, at the basis):** `CLOSURE origin/main origin/main` prints FAIL with (d) false in both files and the rest true. PASS in both files: the turbulence row on `k_epsilon/model.rs`, `k_omega_sst/model.rs`, `reynolds_stress/transport/mod.rs` or `spalart_allmaras/solver.rs`; `des/les.rs` too. FAIL: README only; the label changed with the `constants.rs` href kept; `turbulence/mod.rs` (no impl); a nonexistent `k_epsilon/models.rs`; the row deleted; a fourth `transport closure` row; one word added after "Proteus does not duplicate those domain laws."; README on `k_epsilon` and the chapter on `k_omega_sst`; `constants.rs` kept beside a model row.
- **Not caught:** that the chosen model is the representative one, that the linked URL resolves on GitHub (the check reads the local CFDrs checkout), and the wording of other pages.
- **Next step:** in both files link `k_epsilon/model.rs` (standard k-epsilon) as `[model.rs](...)`; the delivering PR records the choice among the passing paths. Then run `CLOSURE <head> <base>`.

<a id="PRO-DOC-015"></a>
## PRO-DOC-015 — Test the stack chapter's pinned links and closure block [patch]

- **Status:** todo; **priority:** verification; **milestone:** M-thermophysical-laws; **needs:** PRO-DOC-014.
- **basis:** `a1d7ad1d9334a4823eb2e1099959978be87d3a73`. **Class:** [docs] [patch]; effort M.
- **Outcome:** a committed integration test `tests/stack_position.rs` reads `README.md` and `docs/book/stack_position.md` with `include_str!` and asserts, for each file: a GitHub `blob` link whose label names a file or a line range has a label file name that ends the href path, and a label suffix `:a-b` (or `:a`) equals the href fragment `#La-Lb` (or `#La`), with a `:a` label alone resolving against the preceding link's file; every such href carries a 40-digit lowercase SHA; exactly one `CFDrs closure families` heading (README spells `CFDrs` in backticks, forced by `clippy::doc_markdown` on crate docs, and the chapter plain) with exactly the three rows of PRO-DOC-014, each `- <name> ([<file>](<href>))`; and the two files carry the same rows.
- **Read at the basis:** no tree checks these. The label-against-href and `#L` placement checks and the corrected heading regex lived only in the oracles of the board items that PRO-DOC-011 and PRO-DOC-012 deleted on delivery. `src/lib.rs:7` includes the README as crate docs, `tests/` reads neither file, and proteus's workflows name no link checker.
- **Scope:** `tests/stack_position.rs` (new); the two files are read, never edited. Non-goals: that each path exists at its pinned SHA (needs the member checkouts and network; PRO-DOC-014's oracle reads CFDrs), and prose.
- **Acceptance oracle:** `cargo nextest run --locked --all-features --test stack_position` exits 0 at the head and non-zero at the basis (`git ls-tree origin/main tests/stack_position.rs` lists nothing, so the target does not exist), and exits non-zero on a head export with each of these edits, made alike in both files where the link is in both: (1) the `power_law.rs` and `optical.rs` hrefs swapped; (2) the label `casson.rs` on the `power_law.rs` href; (3) `bioheat.rs:76-81` with the href fragment `#L1-L5`; (4) a 39-digit SHA in one href; (5) the chapter's `:33` label on a `#L34` href; (6) the closure heading removed from one file; (7) a fourth row; (8) one row's name changed in one file only.
- **Accepted and rejected (derived, not run):** a test that asserts only that the heading is present passes edits 1 to 5, 7 and 8, and a test over the six retains links alone passes edit 5; this oracle rejects both.
- **Not caught:** that a link resolves, and that a label names the right claim.
- **Next step:** write the test as one function per rule over both files, named for the rule; run the edits on an export through the committed stack command.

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
