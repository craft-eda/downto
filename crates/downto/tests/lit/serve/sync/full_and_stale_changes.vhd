-- A change without a range replaces the whole text. A change whose version
-- is not newer than the buffer's is ignored: here it would bring back the
-- error, and nothing is published for it.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v1
-- CHECK-NEXT: 1:48-1:48 error DT0101 expected an expression
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish a.vhd v2 none
-- CHECK-NEXT: reply 2 null
-- CHECK-NEXT: reply 3 null
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":0}}
replace a.vhd fixed.vhd
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":0}}
stale a.vhd "entity e is end; architecture a of e is signal s : integer := 1 + ; begin end;"
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":0}}
-- FILE: a.vhd
entity e is end;
architecture a of e is signal s : integer := 1 + ; begin end;
-- FILE: fixed.vhd
entity e is end;
architecture a of e is signal s : integer := 1 + 1; begin end;
