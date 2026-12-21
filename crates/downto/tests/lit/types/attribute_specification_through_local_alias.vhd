-- An attribute specification through an alias decorates the object, and
-- stands immediately within the declarative part that declares it, or for
-- an interface object immediately within that of its owner (LRM 7.1,
-- 7.2): a signal of a package in the package, a port of the entity in the
-- entity declarative part, a port of a block in the block, a signal of a
-- block in the block, a variable of a process in the process and a
-- parameter in the body of its subprogram.
-- diag_attribute_specification_alias_elsewhere.vhd and
-- diag_attribute_specification_nested_part.vhd are the twins.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.pk package t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package pk is
  attribute lat : integer;
  signal s : bit;
  alias e is s;
  attribute lat of e : signal is 1;
end package;
use work.pk.lat;
entity al is
  port (p : in bit);
  alias ep is p;
  attribute lat of ep : signal is 2;
end entity;
architecture a of al is
  procedure pp(signal x : in bit) is
    alias ex is x;
    attribute lat of ex : signal is 3;
  begin
  end procedure;
begin
  b : block is
    port (bp : in bit);
    port map (bp => p);
    alias eb is bp;
    attribute lat of eb : signal is 4;
    signal t : bit;
    alias et is t;
    attribute lat of et : signal is 5;
  begin
  end block;
  process is
    variable v : bit;
    alias ev is v;
    attribute lat of ev : variable is 6;
  begin
    wait;
  end process;
end architecture;
