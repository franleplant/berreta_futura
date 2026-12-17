# Introducing Search for Agents

Berreta Futura · 2026-11-30 · ARTICLE · Celso Martinho, Gabriel Massadas, Nelson Duarte

[Article](https://berreta.franleplant.com/026/introducing-search-for-agents/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [What it does](https://berreta.franleplant.com/026/introducing-search-for-agents/#section-what-it-does)
- [How agents find it](https://berreta.franleplant.com/026/introducing-search-for-agents/#section-how-agents-find-it)
- [How agents search](https://berreta.franleplant.com/026/introducing-search-for-agents/#section-how-agents-search)
- [QUERY](https://berreta.franleplant.com/026/introducing-search-for-agents/#section-query)
- [In practice](https://berreta.franleplant.com/026/introducing-search-for-agents/#section-in-practice)
- [Still an AI Search instance](https://berreta.franleplant.com/026/introducing-search-for-agents/#section-still-an-ai-search-instance)

Search for Agents is available today to all customers, including Free (with limits). Turn it on for your zone and Cloudflare creates an AI Search instance, indexes your content, and serves search from your own domain at `/.well-known/search`. Every page advertises the endpoint, so agents can find it. The endpoint returns retrieved content in Markdown, not a generated answer, and accepts both GET and the new HTTP QUERY method. Usage follows AI Search pricing.

## What it does

AI Search could already crawl and index a website. You still had to create the instance by hand, expose the endpoints on your domain, and tell agents where to look. Search for Agents puts all of that behind one toggle, under **Quick Actions** in the dashboard, or through the API.

It follows from Markdown for Agents: the work happens at the network level. The instance starts with default settings. You can enable reranking or change cache settings at any time.

Agents can use it subject to your domain settings: bot management, AI Crawl Control and WAF rules still apply.

## How agents find it

Search isn't much use if the agents don't know it's there. So every HTML page gets metadata in its `<head>`:

```
<meta name="agent:endpoint" content="https://developers.cloudflare.com/.well-known/search?q={query}">
<meta name="agent:method" content="GET">
```

Alongside these come an instruction to search instead of crawling individual pages, and a link to the documentation. With Markdown for Agents enabled, a request with `Accept: text/markdown` gets the same information as YAML front matter. The site, in this way, carries its own index on every page.

## How agents search

```
curl "https://developers.cloudflare.com/.well-known/search?q=cloudflare+artifacts"
```

The response is a ranked list of matching documents, scored, in Markdown. Depending on your AI Search configuration, agents can also ask questions in natural language.

The endpoint returns retrieved content, not a generated answer. The agent already has a model and a conversation with the user; it needs the relevant information from your site, not another model's attempt to answer for it.

## QUERY

RFC 10008, published in June 2026 and coauthored by our own James Snell, defines QUERY: a method that sends search criteria in a request body, safely and idempotently. Adoption is underway. Browser vendors are discussing it; curl and undici have adopted it; other projects are discussing adoption. Search for Agents supports it with a plain text or JSON body:

```
curl -X QUERY 'https://developers.cloudflare.com/.well-known/search' \
  --header 'Content-Type: application/json' \
  --data '{"q":"How many bulk import requests per minute does Email Service allow?"}'
```

## In practice

We enabled it on our Developer Documentation ahead of the announcement. In an OpenCode session, asked "What is the maximum push size for Cloudflare Artifacts?", the agent found the endpoint on the homepage, queried `/.well-known/search`, and returned the correct answer a few seconds later. Once an agent discovers the API, it will likely reuse it within the same session. We've found that agents do a good job of discovering and using it.

## Still an AI Search instance

Because it runs on an AI Search instance in your account, the usual options remain: public REST API or MCP endpoints, Workers bindings, or an embedded search box for human visitors.

Usage follows AI Search pricing, covering ingestion, index storage, and queries, within the included usage and limits of the Workers Free and Paid plans. The developer docs and the Agent Readiness page cover the rest.

## Original sources

- [Introducing Search for Agents](https://blog.cloudflare.com/search-for-agents) · 2026-11-25
