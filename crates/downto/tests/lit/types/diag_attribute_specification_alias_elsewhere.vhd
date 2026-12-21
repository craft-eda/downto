-- An attribute specification through an alias of an object decorates the
-- object, so it stands in the declarative part that declares the object
-- (LRM 7.2); an alias of a signal of a package does not let an
-- architecture decorate it, nor does an alias of a signal of an
-- architecture let a block, a process or a generate in it, even from a
-- subprogram there, nor an alias of a port a process of its entity. NVC
-- 1.23.1 and GHDL 6.1.0 accept each. The twins are
-- attribute_specification_through_local_alias.vhd and
-- lit/bind/rule_attribute_specification_through_object_alias.vhd, whose
-- aliases are of local objects.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:159..162: error[DT0331]: attribute lat of signal s, which alias e denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:359..362: error[DT0331]: attribute lat of signal s2, which alias e2 denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:452..455: error[DT0331]: attribute lat of signal s2, which alias e3 denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:642..645: error[DT0331]: attribute lat of port p, which alias ep denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:903..906: error[DT0331]: attribute lat of signal s4, which alias es denotes, must be specified in the declarative part that declares it
-- CHECK-NOT: error
-- FILE: t.vhd
package pk is
  signal s : bit;
end package;
entity as1 is
end entity;
architecture a of as1 is
  attribute lat : integer;
  alias e is work.pk.s;
  attribute lat of e : signal is 1;
begin
end architecture;
entity as2 is
end entity;
architecture a of as2 is
  attribute lat : integer;
  signal s2 : bit;
begin
  b : block is
    alias e2 is s2;
    attribute lat of e2 : signal is 2;
  begin
  end block;
  process is
    alias e3 is s2;
    attribute lat of e3 : signal is 3;
  begin
    wait;
  end process;
end architecture;
entity as3 is
  port (p : in bit);
  attribute lat : integer;
begin
  process is
    alias ep is p;
    attribute lat of ep : signal is 4;
  begin
    wait;
  end process;
end entity;
entity as4 is
end entity;
architecture a of as4 is
  attribute lat : integer;
  signal s4 : bit;
begin
  g : for i in 0 to 1 generate
    procedure r is
      alias es is s4;
      attribute lat of es : signal is 5;
    begin
    end procedure;
  begin
  end generate;
end architecture;
