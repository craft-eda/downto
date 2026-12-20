library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.cache_pkg.all;

entity cache_dm_tb is
  generic (
    LINE_WORDS     : positive := 4;
    CAPACITY_BYTES : positive := 1024
  );
end entity cache_dm_tb;

architecture sim of cache_dm_tb is
  constant ADDR_BITS : positive := 16;
  constant WORD_BYTES : positive := 4;
  constant LINE_BITS : positive := 8 * WORD_BYTES * LINE_WORDS;

  signal clk : std_ulogic := '0';
  signal rst : std_ulogic := '1';
  signal req, we, hit, fill_req, fill_ack : std_ulogic := '0';
  signal addr, fill_addr : unsigned(ADDR_BITS - 1 downto 0) := (others => '0');
  signal wdata, rdata : std_ulogic_vector(8 * WORD_BYTES - 1 downto 0) := (others => '0');
  signal fill_data : std_ulogic_vector(LINE_BITS - 1 downto 0);

  -- Backing memory returns the word address as data.
  function backing_line(base : unsigned) return std_ulogic_vector is
    variable l : std_ulogic_vector(LINE_BITS - 1 downto 0);
  begin
    for w in 0 to LINE_WORDS - 1 loop
      l(32 * w + 31 downto 32 * w) := std_ulogic_vector(resize(base / WORD_BYTES + w, 32));
    end loop;
    return l;
  end function;
begin
  clk <= not clk after 5 ns;
  rst <= '0' after 20 ns;

  dut : entity work.cache_dm
    generic map (
      ADDR_BITS => ADDR_BITS, WORD_BYTES => WORD_BYTES,
      LINE_WORDS => LINE_WORDS, CAPACITY_BYTES => CAPACITY_BYTES)
    port map (
      clk => clk, rst => rst, req => req, we => we, addr => addr, wdata => wdata,
      rdata => rdata, hit => hit, fill_req => fill_req, fill_addr => fill_addr,
      fill_ack => fill_ack, fill_data => fill_data);

  memory : process (clk) is
  begin
    if rising_edge(clk) then
      fill_ack  <= fill_req and not fill_ack;
      fill_data <= backing_line(fill_addr);
    end if;
  end process memory;

  stimulus : process is
    constant STRIDE : positive := CAPACITY_BYTES;
    type address_list is array (positive range <>) of natural;
    constant TRACE : address_list := (16#0010#, 16#0014#, 16#0010# + STRIDE, 16#0010#, 16#0100#, 16#0104#);
  begin
    wait until rst = '0';
    for t in TRACE'range loop
      addr <= to_unsigned(TRACE(t), ADDR_BITS);
      req  <= '1';
      wait until rising_edge(clk) and hit = '1';
      assert unsigned(rdata) = TRACE(t) / WORD_BYTES
        report "read " & to_hstring(rdata) & " at " & integer'image(TRACE(t)) severity error;
      req <= '0';
      wait until rising_edge(clk);
    end loop;
    wait;
  end process stimulus;
end architecture sim;
