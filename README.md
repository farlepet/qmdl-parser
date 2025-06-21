# QMDL Parser

A tool to parse Qualcomm QMDL logs as collected by tools like QLog or QXDM.

## Usage

Presently, only extended message debug messages are supported, and can only be
output into CSV format.

`qxdm-parser [input.qmdl] [output.csv]`

If the output file is omitted, or `-`, output is printed to stdout. If input
file is omitted, or `-`, input comes from stdin.
