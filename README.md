<h1 align="center">Metagpt - Multi-Agent Software Framework on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6366f1?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Metagpt, multi-agent framework, role-based agents, Windows workflow, spec-driven code</i></p>

<p align="center"><img src="./assets/cover.png" alt="Metagpt on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Install Now</h2>

<p align="center">
  <a href="https://naled1d07.github.io/metagpt/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A contract backend engineer who has run Metagpt for about a year and a half on Windows 11, mostly solo on client projects where the requirement arrives as one or two lines in an email and has to become working code before anyone agrees on scope.

## Opening question

> Q: What does a normal day with Metagpt actually look like for you?

Mostly I drop a one-line requirement into the CLI, let the product manager role expand it into a PRD, and then read the design doc before anything else happens. The agents build a file tree from that. I spend my first hour reviewing markdown, not code. That ordering is the whole point for me.

## On the workflow

> Q: How do you kick off a new project in Metagpt?

I keep a small `requirements.txt` per engagement and run the initialize step once, so the temperature and the max token settings are frozen in config rather than retyped. Then a single `metagpt "<the one line>"` call. If the PRD reads wrong, I stop there and restart rather than patching downstream. Reusing a bad PRD costs more than the second run.

> Q: What does the middle of a session look like?

Lots of interruption. The design doc and the API spec land first, then the code roles run. I read `docs/` and the generated sequence diagrams while they work and correct naming or the schema early, because a fix after the code roles have already written files means I am hand-merging. I rarely let the full pipeline run untouched.
​
> Q: How do you finish and hand off?

I take the workspace folder, prune the generated tests that are pure scaffolding, and commit. The docs directory usually ships as-is because the PRD and design doc are genuinely useful to the client. I keep my own notes outside the repo. The agent output is the starting state of a repo, not the finished one.
​
## Hot takes
​
| Topic | Hot take |
| --- | --- |
| Agent roles | worth learning early |
| Full auto | overrated in practice |
| PRD stage | where the real work happens |
| Token budget | raise it only when stuck |
| Generated tests | best kept at defaults |

## Closing question

> Q: What would you tell someone starting with Metagpt today?

Read the PRD before you let the code roles run, every time. Adopt the habit on day one of editing the requirement text upstream instead of the generated code downstream. One clearer sentence in that first line saves you an hour of merge work later. That single setting, review before generate, changed how I use it.

## Notes
​
Metagpt is an open source project maintained by its own contributors. This page is an independent write-up and is not affiliated with or endorsed by the Metagpt maintainers. Agent behavior, paths, and config keys can change between releases, so check the project repository for the current state.

<!-- m:4863f74454 -->

