-- MAXIMUM is predefined only for arrays of scalar elements (LRM 5.3.2.4).
-- Implicit operations are kept as a superset by type class, so they never
-- hide: the outer constant stays a candidate and typing keeps it.
-- RUN: downto bind --candidates e.vhd | FileCheck %s
-- CHECK: work.c19(a) architecture e.vhd
-- CHECK-NEXT: 79..82 c19 -> work.c19@entity
-- CHECK-NEXT: 115..122 integer -> std.standard.integer@type
-- CHECK-NEXT: 160..167 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 181..184 rec -> work.c19(a).rec@type
-- CHECK-NEXT: 201..208 integer -> std.standard.integer@type
-- CHECK-NEXT: 212..219 maximum -> overloaded(2)
-- CHECK-NEXT: work.c19(a).maximum(recs)@implicit
-- CHECK-NEXT: work.c19.maximum@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity c19 is
  constant maximum : integer := 7;
end entity;
architecture a of c19 is
  type rec is record
    x : integer;
  end record;
  type recs is array (natural range <>) of rec;
  constant c : integer := maximum;
begin
end architecture;
