library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.ram_words_pkg.all;

entity dp_ram_tb is
  generic (DEPTH : positive := 64);
end entity dp_ram_tb;

architecture sim of dp_ram_tb is
  signal clk : std_ulogic := '0';
  signal en, we_a : std_ulogic := '0';
  signal addr_a, addr_b : natural range 0 to DEPTH - 1 := 0;
  signal byte_in, byte_a, byte_b : byte_t;
  signal desc_in, desc_a, desc_b : descriptor_t;
begin
  clk <= not clk after 5 ns;

  bytes : entity work.dp_ram
    generic map (word_t => byte_t, DEPTH => DEPTH, init => byte_pattern)
    port map (
      clk_a => clk, en_a => en, we_a => we_a, addr_a => addr_a, din_a => byte_in, dout_a => byte_a,
      clk_b => clk, en_b => en, we_b => '0', addr_b => addr_b, din_b => x"00", dout_b => byte_b);

  scratch : entity work.dp_ram
    generic map (word_t => byte_t, DEPTH => 16, init => zero_byte, READ_FIRST => false)
    port map (
      clk_a => clk, en_a => en, we_a => we_a, addr_a => addr_a mod 16, din_a => byte_in, dout_a => open,
      clk_b => clk, en_b => en, we_b => '0', addr_b => addr_b mod 16, din_b => x"00", dout_b => open);

  descriptors : entity work.dp_ram
    generic map (word_t => descriptor_t, DEPTH => DEPTH / 4, init => descriptor_at)
    port map (
      clk_a => clk, en_a => en, we_a => we_a, addr_a => addr_a / 4, din_a => desc_in, dout_a => desc_a,
      clk_b => clk, en_b => en, we_b => '0', addr_b => addr_b / 4, din_b => EMPTY_DESCRIPTOR,
      dout_b => desc_b);

  stimulus : process is
  begin
    en <= '1';
    for a in 0 to DEPTH - 1 loop
      addr_b <= a;
      wait until rising_edge(clk);
      wait until rising_edge(clk);
      assert byte_b = byte_pattern(a) report "bad initial byte" severity error;
      assert desc_b = descriptor_at(a / 4) report "bad initial descriptor" severity error;
    end loop;
    byte_in <= x"EE";
    desc_in <= (base => x"FFFF", length => 1, kind => 'z', valid => true);
    we_a    <= '1';
    addr_a  <= DEPTH - 1;
    wait until rising_edge(clk);
    we_a <= '0';
    wait;
  end process stimulus;
end architecture sim;
