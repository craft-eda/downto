-- A partially constrained port keeps each index range its declaration
-- defines and takes only the ranges it leaves open from its actual, at
-- every level of arrays and records (LRM 5.3.2.2 e 1, e 3). The actual
-- then needs, for every element of the port, one that matches (14.3.5):
-- DT0433 when an element of the actual is shorter, in an array element or
-- in a record element.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s1 : arr(0 to 3)(0 to 7)
-- CHECK-NEXT:   signal s2 : arr(0 to 1)(3 downto 0)
-- CHECK-NEXT:   signal r1 : pair
-- CHECK-NEXT:   signal r2 : pair
-- CHECK-NEXT:   ok: work.leaf(x)
-- CHECK-NEXT:     port m : in arr(0 to 3)(7 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT:   bad_element: work.leaf(x)
-- CHECK-NEXT:     port m : in arr(0 to 1)(7 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT:   bad_record: work.leaf(x)
-- CHECK-NEXT:     port m : in arr(0 to 3)(7 downto 0)
-- CHECK-NEXT:     port p : in pair
-- CHECK-NEXT: t.vhd:666..668: error[DT0433]: the actual of port m lacks elements of the port: 8 elements in each element of the port and 4 in each element of its actual (LRM 14.3.5) (in instance :top:bad_element)
-- CHECK-NEXT: t.vhd:736..738: error[DT0433]: the actual of port p lacks elements of the port: 8 elements in element a of the port and 4 in element a of its actual (LRM 14.3.5) (in instance :top:bad_record)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  type arr is array (natural range <>) of bit_vector;
  type pair is record
    a : bit_vector;
    b : bit_vector;
  end record;
end package;
use work.pk.all;
entity leaf is
  port (
    m : in arr(open)(7 downto 0);
    p : in pair(a(7 downto 0)));
end entity;
architecture x of leaf is
begin
end architecture;
use work.pk.all;
entity top is
end entity;
architecture rtl of top is
  signal s1 : arr(0 to 3)(0 to 7);
  signal s2 : arr(0 to 1)(3 downto 0);
  signal r1 : pair(a(0 to 7), b(1 to 2));
  signal r2 : pair(a(3 downto 0), b(1 to 2));
begin
  ok : entity work.leaf port map (m => s1, p => r1);
  bad_element : entity work.leaf port map (m => s2, p => r1);
  bad_record : entity work.leaf port map (m => s1, p => r2);
end architecture;
