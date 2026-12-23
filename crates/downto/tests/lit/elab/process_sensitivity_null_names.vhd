-- The names of a sensitivity list stay in the sensitivity set of its
-- process even when they denote no scalar (LRM 11.3, 10.2): a null signal,
-- a null element, a null record element and a null slice are printed as
-- written with their index values, in an explicit list and in the set of
-- `all`, each once.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic k : natural = 3
-- CHECK-NEXT:   signal n : bit_vector(0 to -1)
-- CHECK-NEXT:   signal e : empties
-- CHECK-NEXT:   signal r : rec
-- CHECK-NEXT:   signal s : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal m : bit_vector(0 to 3)
-- CHECK-NEXT:   a: process
-- CHECK-NEXT:     sensitivity n
-- CHECK-NEXT:   b: process
-- CHECK-NEXT:     sensitivity e(mid), r.f, s(3 downto 4)
-- CHECK-NEXT:   c: process
-- CHECK-NEXT:     sensitivity all: s(2 downto 3)
-- CHECK-NEXT:   d: process
-- CHECK-NEXT:     sensitivity n, s(3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type idx is (lo, mid, hi);
  type empties is array (idx) of bit_vector(0 to -1);
  type rec is record
    f : bit_vector(1 to 0);
    g : bit;
  end record;
end package;
use work.p.all;
entity top is
  generic (k : natural := 3);
end entity;
architecture rtl of top is
  signal n : bit_vector(0 to -1);
  signal e : empties;
  signal r : rec;
  signal s : bit_vector(7 downto 0);
  signal m : bit_vector(0 to 3);
begin
  a : process (n) is
  begin
  end process;
  b : process (e(mid), r.f, s(k downto k + 1)) is
  begin
  end process;
  c : process (all) is
  begin
    m(1 to 0) <= s(k - 1 downto k);
  end process;
  d : process (n, s(k), n) is
  begin
  end process;
end architecture;
