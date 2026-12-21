-- Feeds perfect squares, their neighbours and pseudo-random radicands to
-- both implementations and checks the root property and the remainder.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library math_lib;
use math_lib.sqrt_pkg.all;

entity sqrt_tb is
  generic (
    ROOT_BITS : positive := 12;
    COUNT     : positive := 150
  );
end entity sqrt_tb;

architecture sim of sqrt_tb is
  constant PERIOD : time := 6 ns;
  constant RW     : positive := 2 * ROOT_BITS;
  subtype radicand_t is unsigned(RW - 1 downto 0);
  type radicand_array is array (natural range <>) of radicand_t;

  impure function make_inputs return radicand_array is
    variable r    : radicand_array(0 to COUNT - 1);
    variable lfsr : unsigned(RW - 1 downto 0) := (0 => '1', others => '0');
    variable k    : natural := 0;
    variable sq   : unsigned(RW - 1 downto 0);
  begin
    -- Fixed edge cases first.
    r(0) := (others => '0');
    r(1) := (others => '1');
    r(2) := (0 => '1', others => '0');
    r(3) := shift_left(to_unsigned(1, RW), RW - 1);
    k := 4;
    fill : while k < COUNT loop
      lfsr := lfsr(RW - 2 downto 0) & (lfsr(RW - 1) xnor lfsr(RW / 2) xnor lfsr(1) xnor lfsr(0));
      case k mod 3 is
        when 0 =>
          sq := resize(lfsr(ROOT_BITS - 1 downto 0) * lfsr(ROOT_BITS - 1 downto 0), RW);
          r(k) := sq;                                  -- perfect square
        when 1 =>
          r(k) := r(k - 1) - 1;                        -- just below a square
        when others =>
          r(k) := lfsr;
      end case;
      k := k + 1;
    end loop fill;
    return r;
  end function make_inputs;

  constant INPUTS : radicand_array := make_inputs;

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal start    : std_ulogic := '0';
  signal x_seq    : radicand_t := (others => '0');
  signal ready    : std_ulogic;
  signal valid    : std_ulogic;
  signal root_s   : unsigned(ROOT_BITS - 1 downto 0);
  signal rem_s    : unsigned(ROOT_BITS downto 0);
  signal p_valid  : std_ulogic := '0';
  signal x_pipe   : radicand_t := (others => '0');
  signal p_out    : std_ulogic;
  signal root_p   : unsigned(ROOT_BITS - 1 downto 0);
  signal rem_p    : unsigned(ROOT_BITS downto 0);
  signal seq_done : boolean := false;
  signal pipe_done : boolean := false;

  procedure check(constant tag : in string; constant x : in radicand_t;
                  signal root : in unsigned; signal remainder : in unsigned) is
  begin
    assert is_root(x, root)
      report tag & ": sqrt(" & to_hstring(x) & ") gave " & to_hstring(root) severity failure;
    assert resize(remainder, RW + 2) = residue(x, root)
      report tag & ": remainder " & to_hstring(remainder) & " for " & to_hstring(x)
      severity failure;
  end procedure check;
begin
  clk <= not clk after PERIOD / 2 when not (seq_done and pipe_done);

  seq : entity math_lib.sqrt_seq
    generic map (ROOT_BITS => ROOT_BITS)
    port map (clk => clk, rst => rst, start => start, radicand => x_seq, ready => ready,
              valid => valid, root => root_s, remainder => rem_s);

  pipe : entity math_lib.sqrt_pipe
    generic map (ROOT_BITS => ROOT_BITS)
    port map (clk => clk, in_valid => p_valid, radicand => x_pipe, out_valid => p_out,
              root => root_p, remainder => rem_p);

  sequential : process is
  begin
    wait until falling_edge(clk);
    rst <= '0';
    for i in INPUTS'range loop
      wait until falling_edge(clk) and ready = '1';
      x_seq <= INPUTS(i);
      start <= '1';
      wait until falling_edge(clk);
      start <= '0';
      wait until rising_edge(clk) and valid = '1';
      wait until falling_edge(clk);
      check("seq", INPUTS(i), root_s, rem_s);
    end loop;
    seq_done <= true;
    wait;
  end process sequential;

  pipelined_feed : process is
  begin
    for i in INPUTS'range loop
      wait until falling_edge(clk);
      x_pipe  <= INPUTS(i);
      p_valid <= '1';
    end loop;
    wait until falling_edge(clk);
    p_valid <= '0';
    wait;
  end process pipelined_feed;

  pipelined_check : process is
    variable n : natural := 0;
  begin
    while n < INPUTS'length loop
      wait until falling_edge(clk);
      if p_out = '1' then
        check("pipe", INPUTS(n), root_p, rem_p);
        n := n + 1;
      end if;
    end loop;
    pipe_done <= true;
    wait;
  end process pipelined_check;

  finish : process is
  begin
    wait until seq_done and pipe_done;
    report "sqrt(max) = " & to_hstring(root_s) & ", inputs " & integer'image(INPUTS'length);
    report "sqrt_restoring: PASS";
    wait for PERIOD;
    std.env.finish;
  end process finish;
end architecture sim;
