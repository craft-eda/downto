-- References of a constant declared in a package of library lib1 are found
-- in every file that uses it, in its own library and in another, with the
-- declaration itself only when the client asks to include it. The request
-- may be made at any reference, here in a file that is not open.
-- RUN: downto serve session lib1=a.vhd lib1=b.vhd lib2=c.vhd | FileCheck %s
-- CHECK: reply 1 [{"range":{"end":{"character":27,"line":3},"start":{"character":26,"line":3}},"uri":"file:///work/b.vhd"},{"range":{"end":{"character":31,"line":3},"start":{"character":30,"line":3}},"uri":"file:///work/b.vhd"},{"range":{"end":{"character":48,"line":3},"start":{"character":47,"line":3}},"uri":"file:///work/c.vhd"}]
-- CHECK: reply 2 [{"range":{"end":{"character":12,"line":1},"start":{"character":11,"line":1}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":27,"line":3},"start":{"character":26,"line":3}},"uri":"file:///work/b.vhd"},{"range":{"end":{"character":31,"line":3},"start":{"character":30,"line":3}},"uri":"file:///work/b.vhd"},{"range":{"end":{"character":48,"line":3},"start":{"character":47,"line":3}},"uri":"file:///work/c.vhd"}]
-- FILE: session
initialize
open c.vhd
request 1 textDocument/references {"textDocument":{"uri":"file:///work/c.vhd"},"position":{"line":3,"character":47},"context":{"includeDeclaration":false}}
request 2 textDocument/references {"textDocument":{"uri":"file:///work/c.vhd"},"position":{"line":3,"character":47},"context":{"includeDeclaration":true}}
-- FILE: a.vhd
package p is
  constant k : integer := 3;
end package;
-- FILE: b.vhd
use work.p.all;
entity e is end entity;
architecture a of e is
  constant j : integer := k + k;
begin end architecture;
-- FILE: c.vhd
library lib1;
use lib1.p.all;
entity f is end entity;
architecture a of f is constant m : integer := k; begin end architecture;
