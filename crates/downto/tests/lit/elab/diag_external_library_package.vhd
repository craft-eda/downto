-- A library package is elaborated at the start of the first block that uses
-- it (LRM 14.2), here the root, so a constant of it that reads an object of
-- the root through an external name reads it too early. The names of a
-- library package are absolute, as it is in no region of the hierarchy (LRM
-- 8.7). An alias of an external name declared there denotes its object all
-- the same, and a process of the hierarchy may be sensitive to it and drive
-- it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant c : integer = 3
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     sensitivity ks
-- CHECK-NEXT:     variable v : integer
-- CHECK-NEXT:   d: process
-- CHECK-NEXT:     drives :top:s
-- CHECK-NEXT: t.vhd:41..72: error[DT0465]: c at :top:c is not yet elaborated where the external name is read during elaboration: the package is elaborated at the start of :top, which uses it (LRM 14.2) (in package @work.pk)
-- CHECK-NEXT: t.vhd:142..168: error[DT0459]: the relative pathname c is in a library package, which is in no concurrent region (LRM 8.7) (in package @work.pk)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  constant kc : integer := << constant .top.c : integer >>;
  alias ks is << signal .top.s : bit >>;
  constant kr : integer := << constant c : integer >>;
end package;
use work.pk.all;
entity top is end entity;
architecture rtl of top is
  constant c : integer := 3;
  signal s : bit;
begin
  p : process (ks)
    variable v : integer;
  begin
    v := kc;
  end process;
  d : process begin ks <= '1'; wait; end process;
end architecture;
