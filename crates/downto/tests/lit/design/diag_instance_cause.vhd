-- A call into a generic package that needs the block declaring the instance
-- runs in that block: twice(1) = own(own(1)) = 1 + n + n = 5 (LRM 6.5.5,
-- 14.3.3.5). The error in `wrong`, in a branch the call does not take, does
-- not keep the subtype of s from being known (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 5 to 9) of type 1
-- CHECK-NEXT: generic p : package is new work.calls (w : type 0 = 2; step : subprogram is work.top(rtl).own[std.standard.integer return std.standard.integer]) at
-- CHECK-NEXT: signal s : type 2, unresolved at
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 5 to 9) of type 1
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK-NEXT: constant w of work.top(rtl).c : type 0 = 2 at
-- CHECK-NEXT: signal s : type 2, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- FILE: t.vhd
package other is
  constant wrong : natural := missing;
end package;
package calls is
  generic (
    w : natural;
    function step (x : natural) return natural);
  function twice (x : natural) return natural;
end package;
package body calls is
  function twice (x : natural) return natural is
  begin
    if x > 100 then
      return work.other.wrong;
    end if;
    return step(step(x));
  end function;
end package body;
entity leaf is
  generic (
    package p is new work.calls generic map (<>));
end entity;
architecture rtl of leaf is
  signal s : bit_vector(p.twice(1) to 9);
begin
end architecture;
entity top is
  generic (
    n : natural := 2);
end entity;
architecture rtl of top is
  function own (x : natural) return natural is
  begin
    return x + n;
  end function;
  package c is new work.calls generic map (w => n, step => own);
  signal s : bit_vector(c.twice(1) to 9);
begin
  u : entity work.leaf generic map (p => c);
end architecture;
