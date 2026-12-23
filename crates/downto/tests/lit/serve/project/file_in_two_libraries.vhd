-- A file the command line names in two libraries is analysed in each, as
-- by `downto eval`, and is one document: one publication carries the
-- diagnostics of both copies, and its buffer overlays both, so an edit
-- that repairs the constant clears both.
-- RUN: downto serve session lib1=x.vhd lib2=x.vhd | FileCheck %s
-- CHECK: reply "init"
-- CHECK-NEXT: publish x.vhd
-- CHECK-NEXT: 0:37-0:39 error DT0400 value -1 is outside the range
-- CHECK-NEXT: 0:37-0:39 error DT0400 value -1 is outside the range
-- CHECK-NEXT: publish x.vhd v1
-- CHECK-NEXT: 0:37-0:39 error DT0400
-- CHECK-NEXT: 0:37-0:39 error DT0400
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish x.vhd v2 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open x.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/x.vhd"},"position":{"line":0,"character":0}}
edit x.vhd 0:37 0:39 "1"
-- FILE: x.vhd
package p is constant c : natural := -1; end;
