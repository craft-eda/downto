-- A foreign subprogram without a body has no known value (LRM 4.3, 14.6), wherever it is
-- declared, and an overload of it with a body has (LRM 4.5.3).
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.top(rtl).a : deferred (call)
-- CHECK: constant work.top(rtl).b = 2
-- CHECK: constant work.top(rtl).c : deferred (call)
-- CHECK: constant work.top(rtl).d = 3
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
  function g(x : integer) return integer;
  attribute foreign of f : function is "lib f";
end package;
package body p is
  function g(x : integer) return integer is begin return x + 1; end function;
end package body;
entity top is
end entity;
architecture rtl of top is
  subtype small is integer range 0 to 3;
  function h(x : integer) return integer;
  function h(x : bit) return integer;
  attribute foreign of h [small return integer] : function is "lib h";
  function h(x : bit) return integer is begin return 3; end function;
  constant a : integer := work.p.f(1);
  constant b : integer := work.p.g(1);
  constant c : integer := h(1);
  constant d : integer := h('1');
begin
end architecture;
