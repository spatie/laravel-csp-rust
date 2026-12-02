---
title: Introduction
weight: 1
---

# Set content security policy headers in a Laravel Rust app

By default, scripts on a webpage can send and fetch data to any site they want. This can be a security problem. Imagine one of your JavaScript dependencies sends all keystrokes, including passwords, to a third party website.

Setting Content Security Policy headers helps solve this problem. These headers dictate which sites your site is allowed to contact. This package makes it easy for you to set the right headers.

This documentation does not aim to fully explain all possible usages of CSP and its directives. We highly recommend that you read [Mozilla's documentation on Content Security Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/CSP) before using this package.

Start with [installation and setup](installation-and-setup.md), then [usage](usage.md). You can compose service presets, write custom policies, try changes in report-only mode, and report violations to an endpoint of your choice. Laravel's native nonce handling connects policies to templates and Vite tags.
