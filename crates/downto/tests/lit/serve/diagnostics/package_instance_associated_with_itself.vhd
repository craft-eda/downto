-- A package instance that comes to name itself in its generic map while a
-- buffer is edited, through an alias of its interface package or of a
-- component in it, is reported as depending on itself (LRM 13.5). By its
-- simple name it is visible, but not its declarations (LRM 4.9, 12.3). The
-- server goes on.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish t.vhd v1 none
-- CHECK-NEXT: reply 0
-- CHECK-NEXT: publish t.vhd v2
-- CHECK-NEXT: 10:49-10:50 error DT0211
-- CHECK-NEXT: reply 1
-- CHECK-NEXT: publish t.vhd v3
-- CHECK-NEXT: 10:49-10:50 error DT0211
-- CHECK-NEXT: reply 2
-- CHECK-NEXT: publish t.vhd v4
-- CHECK-NEXT: 10:46-10:48 error DT0214
-- CHECK-NEXT: reply 3
-- CHECK-NEXT: publish t.vhd v5 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open t.vhd
request 0 textDocument/definition {"textDocument":{"uri":"file:///work/t.vhd"},"position":{"line":12,"character":35}}
edit t.vhd 10:49 10:51 "q.pa"
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/t.vhd"},"position":{"line":12,"character":35}}
edit t.vhd 10:49 10:53 "q.a"
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/t.vhd"},"position":{"line":12,"character":35}}
edit t.vhd 10:44 10:52 "q.pa"
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/t.vhd"},"position":{"line":12,"character":35}}
edit t.vhd 10:44 10:48 "work.i1"
-- FILE: t.vhd
package gp is
  generic (k : integer);
  constant n : integer := k;
  component c is end component;
end package;
package gq is
  generic (package ip is new work.gp generic map (<>));
  alias pa is ip;
  alias a is ip.c;
end package;
package q is new work.gq generic map (ip => work.i1);
package u is
  constant n : integer := work.q.pa.n;
end package;
package i1 is new work.gp generic map (k => 1);
