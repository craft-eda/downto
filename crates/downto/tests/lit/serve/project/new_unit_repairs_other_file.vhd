-- A unit added to one file can change the diagnostics of any other: c.vhd
-- uses a package that no file declares until a.vhd declares it, and the
-- server publishes c.vhd without its error.
-- RUN: downto serve session a.vhd c.vhd | FileCheck %s
-- CHECK: reply "init"
-- CHECK-NEXT: publish c.vhd
-- CHECK-NEXT: DT0202
-- CHECK-NEXT: publish a.vhd v1 none
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish a.vhd v2 none
-- CHECK-NEXT: publish c.vhd none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":0}}
edit a.vhd 1:0 1:0 "package q is end;\n"
-- FILE: a.vhd
package pa is end;
-- FILE: c.vhd
use work.q.all; entity e is end;
