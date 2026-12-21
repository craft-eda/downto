library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.cdc_attrs_pkg.all;

entity cdc_bridge_tb is
  generic (
    WIDTH      : positive := 4;
    STAGES     : positive := 3;
    SRC_PERIOD : time := 10 ns;
    DST_PERIOD : time := 7 ns
  );
end entity cdc_bridge_tb;

architecture sim of cdc_bridge_tb is
  subtype word_t is std_ulogic_vector(WIDTH - 1 downto 0);
  type word_array is array (natural range <>) of word_t;
  subtype bit_t is word_t'element;
  subtype history_word_t is word_array'element;

  signal src_clk : std_ulogic := '0';
  signal dst_clk : std_ulogic := '0';
  signal src_q   : word_t := (others => '0');
  signal dst_q   : word_t;
  signal done    : boolean := false;
  attribute clock_domain of src_q : signal is "src";
  attribute clock_domain of dst_q : signal is "dst";
  attribute max_fanout of others : signal is 16;

  constant HALF_SRC : time := SRC_PERIOD / 2;
begin
  assert word_t'ascending = false and word_t'left = WIDTH - 1 severity failure;
  assert history_word_t'length = WIDTH severity failure;
  assert src_q'clock_domain /= dst_q'clock_domain severity failure;
  assert done'max_fanout = 16 severity failure;
  assert DEFAULT_STAGES'owner = "infrastructure" severity failure;
  assert sync_state_t'fsm_encoding = "gray" severity failure;

  src_clk <= not src_clk after HALF_SRC when not done;
  dst_clk <= not dst_clk after DST_PERIOD / 2 when not done;

  sync : entity work.cdc_sync
    generic map (WIDTH => WIDTH, STAGES => STAGES)
    port map (dst_clk => dst_clk, async_d => src_q, sync_q => dst_q);

  check : entity work.cdc_checker
    generic map (SETUP => DST_PERIOD / 10)
    port map (clk => dst_clk, data => src_q);

  source : process is
    variable value   : src_q'subtype := (others => '0');
    variable history : word_array(0 to 7);
    variable lsb     : src_q'element;
  begin
    for i in history'range loop
      wait until rising_edge(src_clk);
      value := std_ulogic_vector(unsigned(value) + 1);
      for b in value'reverse_range loop
        lsb := value(b);
        exit when lsb = '1';
      end loop;
      src_q <= value;
      history(i) := value;
      assert src_q'driving report "source must drive src_q" severity failure;
      assert src_q'driving_value = history(maximum(i - 1, 0)) or i = 0 severity error;
    end loop;
    wait for STAGES * DST_PERIOD + SRC_PERIOD;
    assert dst_q = history(history'high)
      report "synchroniser output " & to_hstring(dst_q) & " /= " & to_hstring(history(history'high))
      severity error;
    report "uninitialised bits read as " & std_ulogic'image(bit_t'base'left) severity note;
    done <= true;
    -- The clocks stop after their pending edges.
    wait for SRC_PERIOD;
    std.env.finish;
  end process source;
end architecture sim;
