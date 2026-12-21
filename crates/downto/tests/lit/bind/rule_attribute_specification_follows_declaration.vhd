-- An attribute specification follows the declaration of the named entity
-- it decorates (LRM 7.2), so an entity designator names only what is
-- declared before it in the declarative part, an alias included;
-- statement labels, declared by statements after the declarative part,
-- are named before them, in a block and a process too. NVC 1.23.1 and GHDL 6.1.0 reject both early
-- specifications and accept the rest.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:95..96: error[DT0206]: t is not declared in this declarative part
-- CHECK-NEXT: e.vhd:149..150: error[DT0206]: f is not declared in this declarative part
-- CHECK-NOT: error
-- FILE: e.vhd
entity sf is
end entity;
architecture a of sf is
  attribute lat : natural;
  attribute lat of t : signal is 1;
  signal t : bit;
  attribute lat of f : signal is 2;
  alias f is t;
  signal u : bit;
  attribute lat of u : signal is 3;
  attribute lat of l : label is 4;
begin
  l : process is
  begin
    wait;
  end process;
  b : block is
    attribute lat of g : label is 5;
  begin
    g : for i in 0 to 1 generate
    end generate;
  end block;
  process is
    attribute lat of lp : label is 6;
  begin
    lp : loop
      wait;
    end loop;
  end process;
end architecture;
