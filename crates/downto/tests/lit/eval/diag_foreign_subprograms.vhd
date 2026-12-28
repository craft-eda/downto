-- The actuals of a foreign function are associated as those of any other (LRM 14.6), and
-- it is not called before its body is elaborated (14.4.2.1). Its body is neither
-- elaborated nor executed (14.4.1, 14.6), so nothing in it is reported for a call.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.small = range 0 to 3
-- CHECK-NEXT: constant work.p.early : error
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: constant work.p(body).f.bad : deferred (subprogram)
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT: constant work.q.good : deferred (call)
-- CHECK-NEXT: constant work.q.wrong : error
-- CHECK-NEXT: constant work.q.never = false
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0413]: f is called before its body is elaborated: the body is in the body of the package being elaborated
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0400]: value 4 is outside the range 0 to 3 of small
-- FILE: t.vhd
package p is
  subtype small is integer range 0 to 3;
  function f(x : small) return integer;
  attribute foreign of f : function is "lib f";
  constant early : integer := f(1);
end package;
package body p is
  function f(x : small) return integer is
    constant bad : small := 9;
  begin
    assert false severity failure;
    return 1;
  end function;
end package body;
package q is
  constant good : integer := work.p.f(1);
  constant wrong : integer := work.p.f(4);
  constant never : boolean := false and work.p.f(1) = 1;
end package;
entity top is end entity;
architecture rtl of top is
begin
  g : if work.p.f(2) = 1 generate
  begin
  end generate;
end architecture;
