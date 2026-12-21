-- The prefix of a user-defined attribute is no element or slice of an
-- object (LRM 8.6); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 93..99 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 93..94 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 98..99 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 137..138 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 166..176 s(0)'width : error
-- CHECK-NEXT: t.vhd:166..176: error[DT0330]: the prefix of a user-defined attribute cannot be an element or slice of an object
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute width : natural;
  signal s : bit_vector(0 to 3);
  attribute width of s : signal is 4;
  constant c : natural := s(0)'width;
begin
end;
