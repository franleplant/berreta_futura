# Group these pieces into issues

Below are the pieces queued for a printed A5 magazine read by software
engineers who build with AI. Each issue is read cover to cover in one sitting,
so its pieces should feel like they belong together: one recognisable subject
that a reader could name after finishing it.

Sort every piece into themed issues:

- Group by what the pieces are about, not by where they came from or by
  format. A model launch sits with the research or engineering it speaks to.
- Pieces that answer or extend each other go in the same issue.
- Make exactly {count} issues: the fewest that hold every piece at {max}
  pieces at most. Find the {count} broadest subjects that cover everything
  rather than splitting into narrower themes. An issue holds at least {min}
  pieces that are not briefs (a brief is a one-page news item and does not
  count toward that minimum) and at most {max} pieces in all.
- Every piece goes into exactly one issue. Leave none out and repeat none.
- Order the pieces inside each issue in a good reading order, and order the
  issues by how strong and coherent they are, strongest first.

Answer with one JSON object and nothing else, no code fence:

{"issues": [{"theme": "a short phrase naming what the issue is about", "articles": ["piece id", "..."]}]}

Pieces:
