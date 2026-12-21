-- Static signal names, and reads that a mode allows (LRM 4.2.2.3, 6.5.2,
-- 8.1, 9.4.3, 10.2): a signal parameter of mode out is assigned, passed
-- to another out parameter and aliased; its attributes are read; index
-- expressions are constants, generics, literals and attributes.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (g : natural := 2);
  port (clk : in bit; vref : linkage bit; q : out bit);
end entity e;

architecture a of e is
  signal s : bit_vector(0 to 7);
  constant c : natural := 3;
  procedure drive(signal line : out bit) is
  begin
    line <= '1';
  end procedure;
  procedure pass(signal o : out bit) is
    alias oa : bit is o;
  begin
    drive(o);
    oa <= '0';
    o <= '1' after 1 ns;
  end procedure;
  procedure watch(signal x : in bit) is
  begin
    wait on x;
  end procedure;
  procedure lengths(signal o : out bit_vector) is
    variable n : natural;
  begin
    n := o'length;
    o <= (o'range => '0');
  end procedure;
begin
  p : process is
    variable v : bit_vector(0 to 7);
  begin
    wait on s(c), s(g), s(1 to 2), s(v'length - 1);
    watch(s(c + 1));
    pass(q);
    lengths(s);
    wait;
  end process p;
end architecture a;
