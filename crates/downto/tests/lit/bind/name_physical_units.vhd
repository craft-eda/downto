-- A physical literal names a unit of a physical type (LRM 5.2.4); units
-- of STD.STANDARD.TIME and of a local physical type are both names.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 62..66 time -> std.standard.time@type
-- CHECK-NEXT: 73..75 ns -> std.standard.ns@unit
-- CHECK-NEXT: 142..144 mm -> work.e(a).mm@unit
-- CHECK-NEXT: 176..180 dist -> work.e(a).dist@type
-- CHECK-NEXT: 186..188 cm -> work.e(a).cm@unit
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  constant t : time := 10 ns;
  type dist is range 0 to 1000
    units
      mm;
      cm = 10 mm;
    end units;
  constant d : dist := 2 cm;
begin
end architecture;
