-- Each entity designator of an attribute specification must denote a named
-- entity of the specification's class (LRM 7.2): ports are signals,
-- generics constants and labels of processes labels.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:455..456: error[DT0218]: s denotes signal s, not a named entity of class variable
-- CHECK-NEXT: e.vhd:493..494: error[DT0218]: c denotes constant c, not a named entity of class signal
-- CHECK-NEXT: e.vhd:604..605: error[DT0218]: f denotes function f, not a named entity of class procedure
-- CHECK-NOT: error
-- FILE: e.vhd
entity ec is
  generic (g : natural := 1);
  port (p : in bit);
  attribute tag : natural;
  attribute tag of p : signal is 1;
  attribute tag of g : constant is 2;
  attribute tag of ec : entity is 3;
end entity;
architecture a of ec is
  signal s : bit;
  constant c : natural := 0;
  type e_t is (one, two);
  function f return natural;
  function f return natural is begin return 0; end function;
  component comp is end component;
  attribute tag of s : variable is 4;
  attribute tag of c : signal is 5;
  attribute tag of e_t : type is 6;
  attribute tag of one : literal is 7;
  attribute tag of f : procedure is 8;
  attribute tag of comp : component is 9;
  attribute tag of a : architecture is 10;
  attribute tag of lbl : label is 11;
begin
  lbl : process begin wait; end process;
end architecture;
