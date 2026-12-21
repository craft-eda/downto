library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.irq_pkg.all;

entity vic_ctrl_tb is
  generic (N_SOURCES : positive := 4);
end entity vic_ctrl_tb;

architecture sim of vic_ctrl_tb is
  function make_triggers(n : positive) return trigger_vector is
    variable result : trigger_vector(0 to n - 1);
  begin
    for i in result'range loop
      result(i) := trigger_t'val(i mod 4);
    end loop;
    return result;
  end function;

  constant TIMER_BITS : positive := 8;
  signal clk       : std_ulogic := '0';
  signal rst_n     : std_ulogic := '0';
  signal sources   : std_ulogic_vector(N_SOURCES - 1 downto 0) := (others => '0');
  signal mask_we   : std_ulogic := '0';
  signal mask_in   : std_ulogic_vector(N_SOURCES - 1 downto 0) := (others => '1');
  signal ack       : std_ulogic := '0';
  signal reload    : unsigned(TIMER_BITS - 1 downto 0) := to_unsigned(5, TIMER_BITS);
  signal mode      : std_ulogic_vector(1 downto 0) := "00";
  signal irq       : std_ulogic;
  signal irq_index : unsigned(index_bits(N_SOURCES + 1) - 1 downto 0);
  signal grant     : std_ulogic_vector(N_SOURCES downto 0);
  signal finished  : boolean := false;
begin
  clk <= not clk after 5 ns when not finished;

  dut : entity work.vic_ctrl
    generic map (N_SOURCES => N_SOURCES, TRIGGERS => make_triggers(N_SOURCES), TIMER_BITS => TIMER_BITS)
    port map (
      clk => clk, rst_n => rst_n, sources => sources, mask_we => mask_we, mask_in => mask_in,
      ack => ack, reload => reload, mode => mode, irq => irq, irq_index => irq_index, grant => grant
    );

  stimulus : process is
    procedure tick(n : positive := 1) is
    begin
      for i in 1 to n loop
        wait until rising_edge(clk);
      end loop;
    end procedure;
    variable served : natural := 0;
  begin
    tick(2);
    rst_n <= '1';
    mask_we <= '1';
    tick;
    mask_we <= '0';
    sources(0) <= '1';
    tick(2);
    assert irq = '1' and irq_index = 0 report "level source not raised" severity error;
    sources(0) <= '0';
    ack <= '1';
    tick;
    ack <= '0';
    mode <= "10";
    tick(20);
    while irq = '1' and served < 10 loop
      ack <= '1';
      tick;
      served := served + 1;
    end loop;
    ack <= '0';
    assert served > 0 report "timer never fired" severity error;
    finished <= true;
    report "seq_assign_2008: PASS";
    wait for 10 ns;
    std.env.finish;
  end process stimulus;
end architecture sim;
