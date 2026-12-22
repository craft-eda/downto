-- A signal actual with more elements than the port leaves the elements
-- past those that match from its left bound unconnected (LRM 9.2.3,
-- 6.5.7.1), at every level: DT0437 then names the level whose index
-- values those are, each element of an array, an index dimension of
-- each element, or an element of a record in each element.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : arr(0 to 1)(4 downto 0)
-- CHECK-NEXT:   signal q : marr(0 to 0)(0 to 1, 0 to 2)
-- CHECK-NEXT:   signal p : parr(0 to 0)
-- CHECK-NEXT:   u: work.leaf(x)
-- CHECK-NEXT:     port m : in arr(0 to 1)(2 downto 0)
-- CHECK-NEXT:     port t : in marr(0 to 0)(0 to 1, 0 to 1)
-- CHECK-NEXT:     port r : in parr(0 to 0)
-- CHECK-NEXT: t.vhd:743..744: warning[DT0437]: port m has fewer elements than its actual: 3 elements in each element of the port and 5 in each element of its actual; indices 1 downto 0 of each element of the actual are not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:u)
-- CHECK-NEXT: t.vhd:751..752: warning[DT0437]: port t has fewer elements than its actual: 2 elements in each element of the port and 3 in each element of its actual in dimension 2; index 2 of each element of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:u)
-- CHECK-NEXT: t.vhd:759..760: warning[DT0437]: port r has fewer elements than its actual: 2 elements in element a of each element of the port and 3 in element a of each element of its actual; index 2 of element a of each element of the actual is not connected to the port (LRM 14.3.5, 6.5.7.1) (in instance :top:u)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  type arr is array (natural range <>) of bit_vector;
  type mat is array (natural range <>, natural range <>) of bit;
  type marr is array (natural range <>) of mat;
  type pair is record
    a : bit_vector;
  end record;
  type parr is array (natural range <>) of pair;
end package;
use work.pk.all;
entity leaf is
  port (
    m : in arr(open)(2 downto 0);
    t : in marr(open)(0 to 1, 0 to 1);
    r : in parr(open)(a(0 to 1)));
end entity;
architecture x of leaf is
begin
end architecture;
use work.pk.all;
entity top is
end entity;
architecture rtl of top is
  signal s : arr(0 to 1)(4 downto 0);
  signal q : marr(0 to 0)(0 to 1, 0 to 2);
  signal p : parr(0 to 0)(a(0 to 2));
begin
  u : entity work.leaf port map (m => s, t => q, r => p);
end architecture;
