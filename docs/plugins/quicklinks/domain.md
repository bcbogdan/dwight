# Quicklinks

The [Quicklinks spec](../QUICKLINKS.md) covers finding a saved link and reviewing the exact address to open or copy. See [Dwight terminology](../../domain.md) for Root Search and [Snippets](../snippets/domain.md) for plain-text templates.

## Language

**Quicklink**:
A saved title, optional keyword and reusable HTTPS address template. The keyword `issues` finds the link; the user supplies the issue search term separately.

**Fixed link**:
A Quicklink whose full address is known in advance. It goes straight to review without prompting for values.

**Fixed origin**:
The scheme, host and port that stay the same on every use. A field can supply a path segment or query value, but it cannot change `github.com` to another host.

**Parameter**:
A value supplied for this use of the link. In `?q={query}`, entering `a&b` produces `?q=a%26b` so the entire term remains one value.

**Resolved URL**:
The complete address after filling in and checking the template. The same address appears in review, Open and Copy URL; only Open hands it to the browser.
