-- A procedure call resolves among the visible procedures by its actuals
-- (LRM 10.7, 12.5).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 153..157 p(1) : procedure via work.e(a).p[1]
-- CHECK-NEXT: 155..156 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 163..171 p(false) : procedure via work.e(a).p[2]
-- CHECK-NEXT: 165..170 false : std.standard.boolean via std.standard.false
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  procedure p(x : integer) is begin end;
  procedure p(x : boolean) is begin end;
begin
  process is
  begin
    p(1);
    p(false);
    wait;
  end process;
end;
