-- A value read through external names flows down a chain in the order of
-- elaboration (LRM 14.2): a generic map actual reads an instance elaborated
-- before it, beside it or deeper below, whose own names read others in
-- turn, and an architecture reads an instance elaborated before its own.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external constant .top.u0.c : integer -> :top:u0:c
-- CHECK-NEXT:   external constant .top.u1.c : integer -> :top:u1:c
-- CHECK-NEXT:   external constant .top.u2.c : integer -> :top:u2:c
-- CHECK-NEXT:   external constant .top.p.v.c : integer -> :top:p:v:c
-- CHECK-NEXT:   external constant .top.q.c : integer -> :top:q:c
-- CHECK-NEXT:   u0: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 1
-- CHECK-NEXT:     constant c : integer = 1
-- CHECK-NEXT:   u1: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 2
-- CHECK-NEXT:     constant c : integer = 2
-- CHECK-NEXT:   u2: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:     constant c : integer = 3
-- CHECK-NEXT:   p: work.pair(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:     v: work.cell(a)
-- CHECK-NEXT:       generic g : integer = 13
-- CHECK-NEXT:       constant c : integer = 13
-- CHECK-NEXT:   q: work.probe(a)
-- CHECK-NEXT:     constant c : integer = 26
-- CHECK-NEXT:     external constant .top.p.v.c : integer -> :top:p:v:c
-- CHECK-NEXT:   u3: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 39
-- CHECK-NEXT:     constant c : integer = 39
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     a: if generate, alternative z
-- CHECK-NEXT:       external constant .top.u3.c : integer -> :top:u3:c
-- CHECK-NEXT:       u: work.cell(a)
-- CHECK-NEXT:         generic g : integer = 39
-- CHECK-NEXT:         constant c : integer = 39
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     a: if generate, alternative nz
-- CHECK-NEXT:       external constant .top.g(0).a.u.c : integer -> :top:g(0):a:u:c
-- CHECK-NEXT:       u: work.cell(a)
-- CHECK-NEXT:         generic g : integer = 40
-- CHECK-NEXT:         constant c : integer = 40
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     a: if generate, alternative nz
-- CHECK-NEXT:       external constant .top.g(1).a.u.c : integer -> :top:g(1):a:u:c
-- CHECK-NEXT:       u: work.cell(a)
-- CHECK-NEXT:         generic g : integer = 41
-- CHECK-NEXT:         constant c : integer = 41
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
entity pair is
  generic (g : integer := 1);
end entity;
architecture a of pair is
begin
  v : entity work.cell generic map (g => g + 10);
end architecture;
entity probe is
end entity;
architecture a of probe is
  constant c : integer := << constant .top.p.v.c : integer >> * 2;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u0 : entity work.cell generic map (g => 1);
  u1 : entity work.cell generic map (g => << constant .top.u0.c : integer >> + 1);
  u2 : entity work.cell generic map (g => << constant .top.u1.c : integer >> + 1);
  p : entity work.pair generic map (g => << constant .top.u2.c : integer >>);
  q : entity work.probe;
  u3 : entity work.cell generic map (g => << constant .top.p.v.c : integer >> + << constant .top.q.c : integer >>);
  g : for i in 0 to 2 generate
    a : if z: i = 0 generate
      u : entity work.cell generic map (g => << constant .top.u3.c : integer >>);
    end z;
    elsif nz: i > 0 generate
      u : entity work.cell generic map (g => << constant .top.g(i - 1).a.u.c : integer >> + 1);
    end nz;
    end generate;
  end generate;
end architecture;
