-- The alias of an element is declared outside the process that reads its
-- user-defined attribute (LRM 8.6). Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 91..101 3 downto 0 : std.standard.integer range
-- CHECK-NEXT: 91..92 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 100..101 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 137..138 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 154..158 s(0) : std.standard.bit index
-- CHECK-NEXT: 154..155 s : std.standard.bit_vector
-- CHECK-NEXT: 156..157 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 173..174 s : std.standard.bit_vector
-- CHECK-NEXT: 233..234 k : std.standard.integer
-- CHECK-NEXT: 238..243 w'lat : std.standard.integer attribute lat
-- CHECK-NEXT: 249..250 k : std.standard.integer
-- CHECK-NEXT: 254..260 el'lat : error
-- CHECK-NEXT: t.vhd:254..260: error[DT0330]: alias el denotes an element or slice of an object, which cannot be the prefix of a user-defined attribute
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute lat : integer;
  signal s : bit_vector(3 downto 0);
  attribute lat of s : signal is 1;
  alias el is s(0);
  alias w is s;
begin
  process is
    variable k : integer;
  begin
    k := w'lat;
    k := el'lat;
    wait;
  end process;
end;
