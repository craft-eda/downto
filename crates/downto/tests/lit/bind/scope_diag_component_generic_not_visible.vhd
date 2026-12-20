-- Component generics and ports are local to the component declaration
-- (LRM 6.8, 12.1): visible to later interface items but not after it.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 84..91 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 113..123 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 124..125 w -> work.e(a).comp.w@generic
-- CHECK-NEXT: 174..181 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 185..186 w -> unresolved
-- CHECK-NEXT: e.vhd:185..186: error[DT0206]: w is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  component comp is
    generic (w : natural := 4);
    port (x : bit_vector(w - 1 downto 0));
  end component;
  constant k : natural := w;
begin
end architecture;
