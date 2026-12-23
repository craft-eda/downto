-- Navigation answers for the text after the edits it follows: a line
-- inserted above a declaration in another open file moves where definition
-- goes, and a rename of the declaration leaves the old name with nothing.
-- RUN: downto serve session a.vhd b.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":12,"line":1},"start":{"character":11,"line":1}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 {"range":{"end":{"character":12,"line":2},"start":{"character":11,"line":2}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 3 null
-- FILE: session
initialize
open a.vhd
open b.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":2,"character":47}}
edit a.vhd 0:12 0:12 "\n  constant z : integer := 0;"
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":2,"character":47}}
edit a.vhd 2:11 2:12 "q"
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":2,"character":47}}
-- FILE: a.vhd
package p is
  constant k : integer := 3;
end package;
-- FILE: b.vhd
use work.p.all;
entity e is end entity;
architecture a of e is constant j : integer := k; begin end architecture;
