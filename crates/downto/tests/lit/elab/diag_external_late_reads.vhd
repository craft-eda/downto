-- A name read during elaboration before its object is elaborated has no
-- value there (LRM 14.2), and the error is reported once: every other read
-- of the same name in that region has none either, as the dump shows with
-- `?`. Here u reads a constant of block b, which comes after u; and
-- function f, which reads a generic of instance w, is called before w is
-- elaborated and again in the generic map of x after it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant early : ?
-- CHECK-NEXT:   external constant .top.w.g : integer -> :top:w:g
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 0
-- CHECK-NEXT:     constant c : ?
-- CHECK-NEXT:     external constant .top.b.k : integer -> :top:b:k
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant k : integer = 5
-- CHECK-NEXT:   w: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 7
-- CHECK-NEXT:     constant c : integer = 12
-- CHECK-NEXT:     external constant .top.b.k : integer -> :top:b:k
-- CHECK-NEXT:   x: work.cell(a)
-- CHECK-NEXT:     generic g : ?
-- CHECK-NEXT:     constant c : ?
-- CHECK-NEXT:     external constant .top.b.k : integer -> :top:b:k
-- CHECK-NEXT: t.vhd:109..142: error[DT0465]: k at :top:b:k is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top:u)
-- CHECK-NEXT: t.vhd:275..308: error[DT0465]: g at :top:w:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := << constant .top.b.k : integer >> + g;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  function f return integer is
  begin
    return << constant .top.w.g : integer >>;
  end function;
  constant early : integer := f;
begin
  u : entity work.cell generic map (g => 0);
  b : block
    constant k : integer := 5;
  begin
  end block;
  w : entity work.cell generic map (g => 7);
  x : entity work.cell generic map (g => f);
end architecture;
