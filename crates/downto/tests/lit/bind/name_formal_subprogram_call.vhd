-- The formal designators of a subprogram call depend on which overload is
-- called, so they wait for overload resolution (LRM 4.6, 6.5.7.1); the
-- actuals resolve normally.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 68..75 integer -> std.standard.integer@type
-- CHECK-NEXT: 85..92 integer -> std.standard.integer@type
-- CHECK-NEXT: 109..110 y -> work.e(a).p.y@parameter
-- CHECK-NEXT: 114..115 x -> work.e(a).p.x@parameter
-- CHECK-NEXT: 170..177 integer -> std.standard.integer@type
-- CHECK-NEXT: 191..192 p -> work.e(a).p@procedure
-- CHECK-NEXT: 193..194 x -> formal
-- CHECK-NEXT: 201..202 y -> formal
-- CHECK-NEXT: 206..207 v -> work.e(a).process#1.v@variable
-- CHECK-NEXT: 214..215 p -> work.e(a).p@procedure
-- CHECK-NEXT: 216..217 y -> formal
-- CHECK-NEXT: 221..222 v -> work.e(a).process#1.v@variable
-- CHECK-NEXT: 224..225 x -> formal
-- CHECK-NEXT: 229..230 v -> work.e(a).process#1.v@variable
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  procedure p(x : in integer; y : out integer) is
  begin
    y := x;
  end procedure;
begin
  process is
    variable v : integer;
  begin
    p(x => 1, y => v);
    p(y => v, x => v);
    wait;
  end process;
end architecture;
