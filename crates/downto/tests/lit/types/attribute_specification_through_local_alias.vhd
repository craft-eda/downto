-- An attribute specification through an alias decorates the object in the
-- declarative part that declares it (LRM 7.2): a port of the entity in the
-- entity declarative part, a signal of a package in the package, a signal
-- of a block in the block, a variable of a process in the process and a
-- parameter in its subprogram. A subprogram or package declared in that
-- declarative part lies within it, so a specification there, through an
-- alias or naming the object, is not diagnosed; LRM 7.1 asks for the same
-- declarative part, and decision 0021 records the dispute. NVC 1.23.1
-- accepts every specification here; GHDL 6.1.0 accepts those through an
-- alias and rejects those that name s3, t2 and v2 from a subprogram.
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
entity ns is
end entity;
architecture a of ns is
  attribute lat : integer;
  signal s1, s2, s3 : bit;
  procedure p is
    alias e is s1;
    attribute lat of e : signal is 5;
  begin
  end procedure;
  package lp is
    alias e is s2;
    attribute lat of e : signal is 6;
  end package;
  procedure q is
    attribute lat of s3 : signal is 7;
  begin
  end procedure;
begin
end architecture;
entity nb is
end entity;
architecture a of nb is
  attribute lat : integer;
  procedure pp(signal x : in bit) is
    alias ex is x;
    attribute lat of ex : signal is 9;
  begin
  end procedure;
begin
  b : block is
    signal t1, t2 : bit;
    procedure p is
      alias et is t1;
      attribute lat of et : signal is 1;
      attribute lat of t2 : signal is 2;
    begin
    end procedure;
  begin
  end block;
  process is
    variable v1, v2 : bit;
    procedure q is
      alias ev is v1;
      attribute lat of ev : variable is 3;
      attribute lat of v2 : variable is 4;
    begin
    end procedure;
  begin
    wait;
  end process;
end architecture;
