-- An instantiation names its generic package through another instance (LRM
-- 4.9, 8.3), so the declarations of the package read the generics of that
-- instance: k = 1 + 3.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant c : natural = 4
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package o is
  generic (w : natural);
  package y is
    generic (u : natural);
    constant k : natural := u + w;
  end package;
end package;
entity top is end entity;
architecture a of top is
  package i is new work.o generic map (w => 3);
  package z is new i.y generic map (u => 1);
  constant c : natural := z.k;
begin end architecture;
