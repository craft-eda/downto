-- Definition of an overloaded name goes to the declaration typing chose
-- for the call: f of an integer and f of a bit go to different
-- declarations, a user-defined "+" goes to its declaration, and the
-- predefined "+" of integer has no defining name, so the reply is null
-- while hover names the operation and its signature.
-- RUN: downto serve session a.vhd b.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":12,"line":2},"start":{"character":11,"line":2}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 {"range":{"end":{"character":12,"line":3},"start":{"character":11,"line":3}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 3 {"range":{"end":{"character":14,"line":4},"start":{"character":11,"line":4}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 4 null
-- CHECK: reply 5 {"contents":{"kind":"plaintext","value":"implicit \"+\" [std.standard.integer, std.standard.integer return std.standard.integer]"},"range":{"end":{"character":15,"line":6},"start":{"character":14,"line":6}}}
-- CHECK: reply 6 {"range":{"end":{"character":12,"line":3},"start":{"character":11,"line":3}},"uri":"file:///work/a.vhd"}
-- FILE: session
initialize
open b.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":6,"character":9}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":7,"character":9}}
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":8,"character":11}}
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":6,"character":14}}
request 5 textDocument/hover {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":6,"character":14}}
request 6 textDocument/declaration {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":7,"character":9}}
-- FILE: a.vhd
package p is
  type rec is record a : integer; end record;
  function f(x : integer) return integer;
  function f(x : bit) return bit;
  function "+"(l, r : rec) return rec;
end package;
package body p is
  function f(x : integer) return integer is begin return x; end function;
  function f(x : bit) return bit is begin return x; end function;
  function "+"(l, r : rec) return rec is begin return l; end function;
end package body;
-- FILE: b.vhd
use work.p.all;
entity top is end entity;
architecture a of top is
  signal s, t : bit; signal i : integer; signal r : rec;
begin
  process begin
    i <= f(i) + f(i);
    t <= f(s);
    r <= r + r;
    wait;
  end process;
end architecture;
