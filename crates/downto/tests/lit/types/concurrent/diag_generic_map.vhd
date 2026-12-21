-- The generic maps of entities, components and blocks: a generic constant
-- without a default needs an actual, the actual has the formal's type, a
-- subprogram actual conforms, a type actual denotes a type, each generic
-- is associated once, positional actuals do not outnumber the generics,
-- and a box default is looked up around the block, not in it (LRM 6.5.6.2,
-- 6.5.7.2, 11.2). NVC 1.23.1 and GHDL 6.1.0 reject each instance and both
-- blocks.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:473..474: error[DT0351]: generic n has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: t.vhd:539..543: error[DT0302]: expression of type a string literal where type integer is required
-- CHECK-NEXT: t.vhd:633..636: error[DT0350]: no visible subprogram neg has a profile conforming to generic f (LRM 6.5.6.2, 4.10)
-- CHECK-NEXT: t.vhd:688..691: error[DT0350]: the actual of a generic type must denote a type or subtype, and inc does not (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:780..781: error[DT0352]: generic n is associated more than once (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:845..846: error[DT0352]: too many actuals: the generic list has 4 generics (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:856..860: error[DT0351]: generic w has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: t.vhd:922..923: error[DT0351]: generic k has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: t.vhd:1056..1057: error[DT0350]: no visible subprogram f has a profile conforming to generic f (default <>) (LRM 6.5.6.2, 4.10)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  generic (
    n : integer;
    type t;
    function f (x : t) return t;
    m : natural := 1
  );
end;
architecture a of sub is
begin
end;

entity e is
end;
architecture a of e is
  function inc (x : integer) return integer is
  begin
    return x + 1;
  end function;
  function neg (x : bit) return bit is
  begin
    return not x;
  end function;
  component comp is
    generic (w : positive);
  end component;
begin
  u1 : entity work.sub generic map (t => integer, f => inc);
  u2 : entity work.sub generic map (n => "ab", t => integer, f => inc);
  u3 : entity work.sub generic map (n => 1, t => integer, f => neg);
  u4 : entity work.sub generic map (n => 1, t => inc, f => inc);
  u5 : entity work.sub generic map (n => 1, t => integer, f => inc, m => 2, n => 3);
  u6 : entity work.sub generic map (1, integer, inc, 2, 3);
  u7 : comp;
  b1 : block is
    generic (k : integer);
    generic map (k => open);
  begin
  end block;
  b2 : block (true) is
    generic (function f (x : integer) return integer is <>);
    generic map (f => open);
  begin
  end block;
end;
