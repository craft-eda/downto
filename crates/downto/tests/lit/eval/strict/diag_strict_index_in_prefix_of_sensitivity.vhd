-- In strict mode a signal in an index expression that the rule for an implicit
-- sensitivity set leaves out, as it is in the prefix of a selected name or a
-- slice name, is an error (LRM 10.2, 11.3 to 11.6, 6.5.6.3, DT0921). One that
-- the set has for another reason is not.
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal index, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal j, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal k, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: the signal is read here
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal k, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NOT: DT0921
-- FILE: t.vhd
entity leaf is port (d : in bit; q : out bit); end entity;
architecture a of leaf is begin q <= d; end architecture;
entity e is
  port (i, j, k : in integer range 0 to 3; q : out bit_vector(0 to 6); z : out bit_vector(1 downto 0));
end entity;
architecture a of e is
  type rec is record d : bit; s : bit_vector(3 downto 0); end record;
  type recs is array (0 to 3) of rec;
  signal mem : recs;
  signal index : integer_vector(0 to 1);
  component leaf is port (d : in bit; q : out bit); end component;
begin
  selected : q(0) <= mem(i).d;
  slice : z <= mem(i).s(1 downto 0);
  -- The signal i is in the set by the condition.
  known : q(1) <= mem(i).d when i = 1 else '0';
  indexed : q(2) <= mem(i).s(j);
  constant_index : q(3) <= mem(1).d;
  element : q(4) <= mem(index(0)).d;
  element_known : q(5) <= mem(index(0)).d when index(0) = 1 else '0';
  instance : leaf port map (d => mem(j).d and mem(0).d, q => q(6));
  every : process (all)
    impure function read return bit is begin return mem(k).d; end function;
    variable v : bit;
  begin
    v := read;
  end process;
  waiting : process begin
    wait until mem(k).d = '1';
    wait on mem until mem(k).d = '1';
    wait;
  end process;
  -- No implicit set.
  listed : process (mem) variable v : bit; begin v := mem(i).d; end process;
end architecture;
