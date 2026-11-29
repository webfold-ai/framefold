# Conversion notice — FSL-1.1-ALv2 to Apache-2.0

**Effective 2026-11-29**, framefold is licensed under the **Apache License, Version 2.0**. The `LICENSE` file in this
repository is the Apache License 2.0, in full.

## What changed, and under which clause

framefold was released under the **Functional Source License, Version 1.1, with the ALv2 (Apache-2.0) Future License**
(FSL-1.1-ALv2). Its `Grant of Future License` clause reads:

> We hereby irrevocably grant you an additional license to use the Software under the Apache License, Version 2.0 that
> is effective on the second anniversary of the date we make the Software available. On or after that date, you may use
> the Software under the Apache License, Version 2.0, in which case the following will apply: [the Apache-2.0 notice]

That grant becomes effective on its own two years after the first release. This conversion is the Licensor exercising
the same Apache-2.0 grant **early**, which the copyright holder is free to do at any time; the FSL grants it, and it
does not restrict the Licensor from granting it sooner. The notice above is the one the FSL itself specifies for the
converted licence, and it is reproduced in `LICENSE`.

## Which versions this covers

- **From this commit onwards** — the source in this repository, and every release cut from it — is Apache-2.0.
- **`v0.1.0`**, the one release published before the conversion, remains under FSL-1.1-ALv2. The FSL grants licence
  terms *per version* ("the Software is each version of the software that we make available under these Terms and
  Conditions"), so converting the tree does not retroactively relicense what was already published. Its own
  `Grant of Future License` still converts it to Apache-2.0 on its second anniversary.

## What this does not change

framefold's dependencies keep their own licences. `ruler` and `transcode` (Ptyktos substrate crates) are FSL-1.1-ALv2
and are unchanged by this notice; `brotli` and `rquickjs` are on their own terms. `deny.toml` keeps the
`FSL-1.1-ALv2` allowance in the permitted list for exactly that reason, alongside `Apache-2.0` for the rest.

## Copyright

The copyright is unchanged: **Copyright 2026 Ptyktos**. The Apache-2.0 grant adds the patent grant and the
contribution terms on top of what the FSL already granted for non-competing uses; it does not take anything away.
