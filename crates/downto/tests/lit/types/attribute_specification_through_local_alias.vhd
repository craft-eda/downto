-- An attribute specification through an alias decorates the object in the
-- declarative part that declares it (LRM 7.2): a port of the entity in the
-- entity declarative part, a signal of a package in the package, a signal
-- of a block in the block and a variable of a process in the process.
-- NVC 1.23.1 and GHDL 6.1.0 accept it.
-- diag_attribute_specification_alias_elsewhere.vhd is the twin.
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
begin
  b : block is
    signal t : bit;
    alias et is t;
    attribute lat of et : signal is 3;
  begin
  end block;
  process is
    variable v : bit;
    alias ev is v;
    attribute lat of ev : variable is 4;
  begin
    wait;
  end process;
end architecture;
