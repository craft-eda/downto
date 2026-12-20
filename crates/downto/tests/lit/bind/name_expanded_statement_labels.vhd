-- The label of an enclosing block, process or loop statement may prefix an
-- expanded name of a declaration in that statement, including a loop
-- parameter (LRM 8.3, 10.10).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 101..104 bit -> std.standard.bit@type
-- CHECK-NEXT: 118..119 t -> work.e(a).b.t@signal
-- CHECK-NEXT: 123..124 b -> work.e(a).b@label
-- CHECK-NEXT: 125..126 t -> work.e(a).b.t@signal
-- CHECK-NEXT: 176..183 integer -> std.standard.integer@type
-- CHECK-NEXT: 197..198 v -> work.e(a).pr.v@variable
-- CHECK-NEXT: 202..204 pr -> work.e(a).pr@label
-- CHECK-NEXT: 205..206 v -> work.e(a).pr.v@variable
-- CHECK-NEXT: 243..244 v -> work.e(a).pr.v@variable
-- CHECK-NEXT: 248..249 l -> work.e(a).pr.l@label
-- CHECK-NEXT: 250..251 i -> work.e(a).pr.l.i@loop-parameter
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  b : block is
    signal t : bit;
  begin
    t <= b.t;
  end block;
  pr : process is
    variable v : integer;
  begin
    v := pr.v;
    l : for i in 0 to 1 loop
      v := l.i;
    end loop;
    wait;
  end process;
end architecture;
