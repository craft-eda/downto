-- A user-defined attribute of a named entity has a value only where an
-- attribute specification in the entity's declarative part has decorated it
-- (LRM 7.2): before the specification the attribute name is an error, as it
-- is with no specification at all. Others applies like a name; uses in a
-- process and of an entity's port are after the specifications.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:323..329: error[DT0213]: count is decorated with attribute period only after this use
-- CHECK-NEXT: e.vhd:455..460: error[DT0213]: other is decorated with attribute width only after this use
-- CHECK-NEXT: e.vhd:619..624: error[DT0206]: no attribute specification gives count attribute depth
-- CHECK-NOT: error
-- FILE: e.vhd
entity at is
  port (p : in natural);
  attribute pin : natural;
  attribute pin of p : signal is 3;
end entity;
architecture a of at is
  attribute period : natural;
  attribute width : natural;
  attribute depth : natural;
  signal count : natural := 0;
  signal other : natural := 0;
  constant early : natural := count'period;
  attribute period of count : signal is 1024;
  constant late : natural := count'period;
  constant none : natural := other'width;
  attribute width of others : signal is 8;
  constant rest : natural := other'width;
  constant port_pin : natural := p'pin;
  constant d : natural := count'depth;
begin
  process
    variable v : natural := count'period + p'pin;
  begin
    wait;
  end process;
end architecture;
