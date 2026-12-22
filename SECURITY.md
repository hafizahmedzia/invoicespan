# Security

## Report a problem

Please report security problems in private: [open a private report](https://github.com/hafizahmedzia/invoicespan/security/advisories/new). Do not open a public issue for them.

Say which version you use (`ispan --version`), what happens and how to repeat it. Use an invented invoice, never a real one. InvoiceSpan has one maintainer and promises no response time.

These count as security problems:

- `ispan` says `PASS` although a check did not run, did not finish or found a fatal error
- a masked report or a support report shows a name, address, account number, tax ID or file name
- an invoice is written to disk or sent over the network
- rules are used although their checksum is wrong
- a small file makes `ispan` crash or run without end

## Supported versions

Only the newest version gets fixes. There are no long-term versions before 1.0.
