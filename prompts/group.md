# Group these pieces into issues

Below are the pieces queued for a printed A5 magazine read by software
engineers who build with AI. Each issue is read cover to cover in one sitting,
so its pieces should feel like they belong together: one recognisable subject
that a reader could name after finishing it.

Sort every piece into themed issues:

- Group by what the pieces are about, not by where they came from or by
  format. A model launch sits with the research or engineering it speaks to.
- Pieces that answer or extend each other go in the same issue.
- Decide the issues the way an editor would: first find the subjects these
  pieces are really about, then decide which subjects share an issue. The
  number of issues follows from the subjects, not from the number of pieces.
- An issue is a broad subject a reader could name, such as "building with
  agents" or "proving software correct", not a narrow topic. Merge two
  subjects into one issue when a reader would happily read them together;
  keep them apart only when they would pull the issue in two directions.
- An issue holds at most {max} pieces in all and at least {min} pieces that
  are not briefs (a brief is a one-page news item and does not count toward
  that minimum). The cap is a size limit, not a target: when a subject
  overflows it, split it where the reading naturally divides, and when a
  subject is too small to stand alone, place its pieces with the subject
  they sit closest to.
- Every piece goes into exactly one issue. Leave none out and repeat none.
- Order the pieces inside each issue in a good reading order, and order the
  issues by how strong and coherent they are, strongest first.

Answer with one JSON object and nothing else, no code fence:

{"issues": [{"theme": "a short phrase naming what the issue is about", "articles": ["piece id", "..."]}]}

Pieces:
