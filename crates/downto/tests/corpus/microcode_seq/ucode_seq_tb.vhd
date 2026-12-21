-- Runs every macro operation on pseudo-random operands and compares the
-- result with a behavioural reference.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library ucode_lib;
use ucode_lib.ucode_pkg.all;
use ucode_lib.ucode_rom_pkg.all;

entity ucode_seq_tb is
  generic (
    ROUNDS    : positive := 12;
    OPERAND_W : positive := 8
  );
end entity ucode_seq_tb;

architecture sim of ucode_seq_tb is
  signal clk    : std_ulogic := '0';
  signal rst    : std_ulogic := '1';
  signal start  : std_ulogic := '0';
  signal opcode : macro_op_t := m_mul;
  signal a_in   : data_t := (others => '0');
  signal b_in   : data_t := (others => '0');
  signal result : data_t;
  signal done   : std_ulogic;
  signal busy   : std_ulogic;
  signal cycles : natural;
  signal stop   : boolean := false;

  function reference(op : macro_op_t; a, b : natural) return natural is
    variable x, y, n : natural;
  begin
    case op is
      when m_mul => return (a * b) mod 2 ** 16;
      when m_gcd =>
        x := a;
        y := b;
        while y /= 0 loop
          n := x mod y;
          x := y;
          y := n;
        end loop;
        return x;
      when m_popcount =>
        x := a;
        n := 0;
        while x /= 0 loop
          n := n + x mod 2;
          x := x / 2;
        end loop;
        return n;
      when m_max =>
        if a >= b then
          return a;
        end if;
        return b;
    end case;
  end function reference;
begin
  clk <= not clk after 5 ns when not stop else '0';

  dut : entity ucode_lib.ucode_seq
    port map (clk => clk, rst => rst, start => start, opcode => opcode, a_in => a_in,
              b_in => b_in, result => result, done => done, busy => busy, cycles => cycles);

  stimulus : process is
    variable seed  : natural := 12345;
    variable a, b  : natural;
    variable total : natural := 0;
  begin
    wait for 20 ns;
    rst <= '0';
    for round in 1 to ROUNDS loop
      for op in macro_op_t loop
        seed := (seed * 75 + 74) mod 65537;
        a := seed mod 2 ** OPERAND_W;
        seed := (seed * 75 + 74) mod 65537;
        b := seed mod 2 ** OPERAND_W;
        if op = m_gcd and a = 0 then
          a := 1;
        end if;
        wait until falling_edge(clk);
        opcode <= op;
        a_in   <= to_unsigned(a, 16);
        b_in   <= to_unsigned(b, 16);
        start  <= '1';
        wait until falling_edge(clk);
        start <= '0';
        assert busy = '1' severity failure;
        wait until done = '1' for 20 us;
        assert done = '1' report macro_op_t'image(op) & " timed out" severity failure;
        assert to_integer(result) = reference(op, a, b)
          report macro_op_t'image(op) & "(" & integer'image(a) & ", " & integer'image(b)
            & ") = " & integer'image(to_integer(result)) & ", expected "
            & integer'image(reference(op, a, b))
          severity failure;
        total := total + cycles;
      end loop;
    end loop;
    report "ucode_seq: " & integer'image(total) & " micro cycles";
    report "microcode_seq: PASS";
    stop <= true;
    wait for 10 ns;
    std.env.finish;
  end process stimulus;
end architecture sim;
