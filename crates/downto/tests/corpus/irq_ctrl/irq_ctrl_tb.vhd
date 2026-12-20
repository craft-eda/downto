library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std_unsigned.all;
use std.env.finish;

entity irq_ctrl_tb is
  generic (SOURCES : positive := 8);
end entity irq_ctrl_tb;

architecture sim of irq_ctrl_tb is
  constant PERIOD : time := 10 ns;
  constant BASE   : natural := 16#40#;

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal irq_in  : std_ulogic_vector(SOURCES - 1 downto 0) := (others => '0');
  signal mask_we : std_ulogic := '0';
  signal mask_wd : std_ulogic_vector(SOURCES - 1 downto 0) := (others => '1');
  signal ack     : std_ulogic := '0';
  signal pending : std_ulogic_vector(SOURCES - 1 downto 0);
  signal irq_out : std_ulogic;
  signal vector  : std_ulogic_vector(7 downto 0);
  signal status  : std_ulogic_vector(1 downto 0);
  signal storm   : std_ulogic;
  signal wake    : std_ulogic;
  signal vref    : bit;
  signal done    : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity work.irq_ctrl
    generic map (SOURCES => SOURCES, VECTOR_BASE => BASE)
    port map (
      clk => clk, rst => rst, irq_in => irq_in, mask_we => mask_we, mask_wd => mask_wd,
      ack => ack, pending => pending, irq_out => irq_out, vector => vector,
      status => status, storm => storm, wake => wake, vref => vref
    );

  stimulus : process is
    procedure raise(n : natural) is
    begin
      irq_in(n) <= '1';
      wait until rising_edge(clk);
      irq_in(n) <= '0';
    end procedure;

    procedure service(expected : natural) is
    begin
      wait until rising_edge(clk) and irq_out = '1';
      wait for 1 ns;
      assert to_integer(vector) = BASE + expected
        report "vector " & to_hstring(vector) & " for source " & integer'image(expected)
        severity error;
      ack <= '1';
      wait until rising_edge(clk);
      ack <= '0';
    end procedure;
  begin
    wait for 3 * PERIOD;
    rst <= '0';
    wait until rising_edge(clk);

    raise(SOURCES - 1);
    service(SOURCES - 1);

    irq_in(1) <= '1';
    irq_in(SOURCES - 2) <= '1';
    wait until rising_edge(clk);
    irq_in <= (others => '0');
    service(1);
    service(SOURCES - 2);

    mask_wd <= (0 => '0', others => '1');
    mask_we <= '1';
    wait until rising_edge(clk);
    mask_we <= '0';
    raise(0);
    wait for 4 * PERIOD;
    assert irq_out = '0' report "masked source raised an interrupt" severity error;
    assert pending = (pending'range => '0') severity error;

    done <= true;
    finish;
  end process stimulus;
end architecture sim;
