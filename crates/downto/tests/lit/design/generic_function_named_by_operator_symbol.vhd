-- The callee of a generic function that the map names by its operator symbol
-- is the actual (LRM 6.5.4, 6.5.7.1), as it is by position: both functions
-- return a * b, and the subtypes of their parameters are known. The same for
-- the maps of a design entity and of a component and its binding, where the
-- "+" of the entity is the "-" of the component, which is the mod of the map.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: unknown
-- CHECK: generic "+" : subprogram is predefined binary Mul of std.standard.integer
-- CHECK-NOT: unknown
-- CHECK: o <= (i * 3) : type 0
-- CHECK-NOT: unknown
-- CHECK: generic "+" : subprogram is predefined binary Mod of std.standard.integer
-- CHECK-NOT: unknown
-- CHECK: o <= (i mod 4) : type 0
-- CHECK-NOT: unknown
-- CHECK: subprogram 0: function work.top(rtl).named.sum
-- CHECK-NEXT: parameter a : constant in type 0
-- CHECK-NEXT: parameter b : constant in type 0
-- CHECK-NEXT: return value (a * b) : type 0
-- CHECK-NEXT: subprogram 1: function work.top(rtl).positional.sum
-- CHECK-NEXT: parameter a : constant in type 0
-- CHECK-NEXT: parameter b : constant in type 0
-- CHECK-NEXT: return value (a * b) : type 0
-- CHECK-NOT: unknown
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package ops is
  generic (type t; function "+"(l, r : t) return t);
  function sum(a, b : t) return t;
end package;
package body ops is
  function sum(a, b : t) return t is
  begin
    return a + b;
  end function;
end package body;
entity sub is
  generic (type t; function "+"(l, r : t) return t; g : t);
  port (i : in t; o : out t);
end entity;
architecture rtl of sub is
begin
  o <= i + g;
end architecture;
entity top is
  port (i : in integer; j, k, l, m : out integer);
end entity;
architecture rtl of top is
  package named is new work.ops generic map (t => integer, "+" => "*");
  package positional is new work.ops generic map (integer, "*");
  component comp is
    generic (type t; function "+"(l, r : t) return t; function minus(l, r : t) return t; g : t);
    port (i : in t; o : out t);
  end component;
  for uc : comp use entity work.sub generic map (t => t, "+" => minus, g => g);
begin
  j <= named.sum(i, i);
  k <= positional.sum(i, i);
  ue : entity work.sub generic map (t => integer, "+" => "*", g => 3) port map (i, l);
  uc : component comp
    generic map (t => integer, "+" => "*", minus => "mod", g => 4) port map (i, m);
end architecture;
