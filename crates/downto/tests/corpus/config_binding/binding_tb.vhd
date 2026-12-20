-- Runs three bindings of the dot-product engine side by side: a component
-- bound by the configuration below, a configuration instantiated directly
-- and an entity with an explicit architecture.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library arith_lib;
use arith_lib.mac_pkg.all;

entity binding_tb is
  generic (
    WIDTH   : positive := 8;
    TERMS   : positive := 4;
    VECTORS : positive := 30);
end entity binding_tb;

architecture sim of binding_tb is
  constant RW     : positive := result_width(WIDTH, TERMS);
  constant PERIOD : time     := 10 ns;

  component mac_comp is
    generic (W, T : positive);
    port (
      clk, rst, go : in  std_ulogic;
      a, b         : in  operand_array_t;
      acc          : out unsigned;
      ready        : out std_ulogic);
  end component mac_comp;

  signal clk          : std_ulogic := '0';
  signal rst          : std_ulogic := '1';
  signal go           : std_ulogic := '0';
  signal a, b         : operand_array_t(0 to TERMS - 1)(WIDTH - 1 downto 0) := (others => (others => '0'));
  signal acc_fast     : unsigned(RW - 1 downto 0);
  signal acc_ripple   : unsigned(RW - 1 downto 0);
  signal acc_ref      : unsigned(RW - 1 downto 0);
  signal ready_fast   : std_ulogic;
  signal ready_ripple : std_ulogic;
  signal ready_ref    : std_ulogic;
  signal done         : boolean    := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  u_fast : mac_comp
    generic map (W => WIDTH, T => TERMS)
    port map (clk, rst, go, a, b, acc_fast, ready_fast);

  u_ripple : configuration arith_lib.mac_ripple
    generic map (WIDTH => WIDTH, TERMS => TERMS)
    port map (
      clk => clk, rst => rst, start => go, a_in => a, b_in => b,
      result => acc_ripple, done => ready_ripple);

  u_ref : entity arith_lib.mac_engine(behavioural)
    generic map (WIDTH => WIDTH, TERMS => TERMS)
    port map (
      clk => clk, rst => rst, start => go, a_in => a, b_in => b,
      result => acc_ref, done => ready_ref);

  stimulus : process is
    variable state    : natural := 12345;
    variable va, vb   : operand_array_t(0 to TERMS - 1)(WIDTH - 1 downto 0);
    variable expected : natural;

    procedure next_random (variable s : inout natural; variable v : out unsigned) is
    begin
      s := (s * 1103 + 12347) mod 65521;
      v := to_unsigned(s mod 2 ** v'length, v'length);
    end procedure next_random;
  begin
    wait for 2 * PERIOD;
    wait until falling_edge(clk);
    rst <= '0';
    for n in 1 to VECTORS loop
      for i in 0 to TERMS - 1 loop
        if n = 1 then
          va(i) := (others => '1');          -- largest operands first
          vb(i) := (others => '1');
        else
          next_random(state, va(i));
          next_random(state, vb(i));
        end if;
      end loop;
      expected := dot(va, vb);
      a  <= va;
      b  <= vb;
      go <= '1';
      wait until falling_edge(clk);
      go <= '0';
      wait until falling_edge(clk) and ready_ref = '1' for 10 * PERIOD;
      assert ready_fast = '1' and ready_ripple = '1' and ready_ref = '1'
        report "vector " & natural'image(n) & ": not all engines finished" severity failure;
      assert to_integer(acc_ref) = expected
        report "reference engine: " & natural'image(to_integer(acc_ref))
               & ", expected " & natural'image(expected)
        severity failure;
      assert acc_fast = acc_ref
        report "lookahead engine: " & to_hstring(acc_fast) & " /= " & to_hstring(acc_ref)
        severity failure;
      assert acc_ripple = acc_ref
        report "ripple engine: " & to_hstring(acc_ripple) & " /= " & to_hstring(acc_ref)
        severity failure;
    end loop;
    report "checked " & natural'image(VECTORS) & " dot products of "
           & natural'image(TERMS) & " terms";
    report "config_binding: PASS";
    done <= true;
    std.env.finish;
  end process stimulus;
end architecture sim;

configuration binding_tb_cfg of binding_tb is
  for sim
    for u_fast : mac_comp
      use configuration arith_lib.mac_fast
        generic map (WIDTH => W, TERMS => T)
        port map (
          clk => clk, rst => rst, start => go, a_in => a, b_in => b,
          result => acc, done => ready);
    end for;
  end for;
end configuration binding_tb_cfg;
