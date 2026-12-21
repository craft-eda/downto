-- An attribute of an alias is one of the aliased name (LRM 8.6), here a
-- record element, which no user-defined attribute takes. Both reference
-- tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 179..180 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 196..199 r.g : std.standard.bit element g
-- CHECK-NEXT: 196..197 r : work.e(a).r_t
-- CHECK-NEXT: 258..259 k : std.standard.integer
-- CHECK-NEXT: 263..269 rg'pin : error
-- CHECK-NEXT: t.vhd:263..269: error[DT0330]: alias rg denotes an element or slice of an object, which cannot be the prefix of a user-defined attribute
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type r_t is record
    f : bit;
    g : bit;
  end record;
  attribute pin : integer;
  signal r : r_t;
  attribute pin of r : signal is 2;
  alias rg is r.g;
begin
  process is
    variable k : integer;
  begin
    k := rg'pin;
    wait;
  end process;
end;
