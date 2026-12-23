-- A file analysed again because another file changed has its uses found
-- anew. Renaming constant g of p.vhd to h makes g in a.vhd denote package
-- g of g.vhd, which a.vhd did not use before; renaming the constant c of
-- g.vhd then reaches a.vhd, whose g.c is no longer declared.
-- RUN: downto serve session a.vhd p.vhd g.vhd | FileCheck %s
-- CHECK: reply "init"
-- CHECK-NEXT: publish a.vhd
-- CHECK-NEXT: 0:96-0:97 error DT0207 g is ambiguous
-- CHECK-NEXT: publish a.vhd none
-- CHECK-NEXT: publish p.vhd v2 none
-- CHECK-NEXT: error 1 -32601
-- CHECK-NEXT: publish a.vhd
-- CHECK-NEXT: 0:98-0:99 error DT0214 c is not declared in package work.g
-- CHECK-NEXT: publish g.vhd v2 none
-- CHECK-NEXT: publish p.vhd v2 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open p.vhd
edit p.vhd 0:64 0:65 "h"
request 1 x
open g.vhd
edit g.vhd 0:22 0:23 "d"
-- FILE: a.vhd
use work.all; use work.p.all; entity a is end; architecture rtl of a is constant k : integer := g.c; begin end;
-- FILE: p.vhd
package p is type r is record c : integer; end record; constant g : r := (c => 1); end;
-- FILE: g.vhd
package g is constant c : integer := 2; end;
