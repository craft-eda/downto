-- A method name selected from an object of a protected type is an
-- occurrence of the method typing chose: definition goes to the method's
-- declaration, and its references include the call.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":17,"line":2},"start":{"character":14,"line":2}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 [{"range":{"end":{"character":17,"line":9},"start":{"character":14,"line":9}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":10,"line":20},"start":{"character":7,"line":20}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 3 {"contents":{"kind":"plaintext","value":"function work.p.counter.get : [std.standard.integer return std.standard.integer]"},"range":{"end":{"character":31,"line":21},"start":{"character":28,"line":21}}}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":20,"character":7}}
request 2 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":2,"character":14},"context":{"includeDeclaration":false}}
request 3 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":21,"character":28}}
-- FILE: a.vhd
package p is
  type counter is protected
    procedure inc;
    impure function get (x : integer) return integer;
  end protected;
end package;
package body p is
  type counter is protected body
    variable n : integer := 0;
    procedure inc is begin n := n + 1; end procedure;
    impure function get (x : integer) return integer is begin return n + x; end function;
  end protected body;
end package body;
use work.p.all;
entity e is end entity;
architecture a of e is
begin
  process
    variable sv : counter;
  begin
    sv.inc;
    report integer'image(sv.get(1));
    wait;
  end process;
end architecture;
