library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;

library ecc_lib;
use ecc_lib.secded_pkg.all;

entity secded_tb is
  generic (DATA_WIDTH : positive := 16);
end entity secded_tb;

architecture sim of secded_tb is
  constant CODE_BITS : positive := code_width(DATA_WIDTH);
  subtype word_t is std_ulogic_vector(DATA_WIDTH - 1 downto 0);
  subtype code_t is std_ulogic_vector(0 to CODE_BITS - 1);

  signal clk       : std_ulogic := '0';
  signal data_in   : word_t := (others => '0');
  signal clean_code, bad_code : code_t;
  signal data_out  : word_t;
  signal syndrome  : unsigned(check_bits(DATA_WIDTH) - 1 downto 0);
  signal status    : status_t;
  signal error_a, error_b : integer range -1 to CODE_BITS - 1 := -1;
begin
  clk <= not clk after 5 ns;

  enc : entity ecc_lib.secded_encoder
    generic map (DATA_WIDTH => DATA_WIDTH)
    port map (clk => clk, data => data_in, code => clean_code);

  inject : process (all) is
    variable c : code_t;
  begin
    c := clean_code;
    if error_a >= 0 then
      c(error_a) := not c(error_a);
    end if;
    if error_b >= 0 then
      c(error_b) := not c(error_b);
    end if;
    bad_code <= c;
  end process inject;

  dec : entity ecc_lib.secded_decoder
    generic map (DATA_WIDTH => DATA_WIDTH)
    port map (clk => clk, code => bad_code, data => data_out, syndrome => syndrome, status => status);

  stimulus : process is
    procedure apply(value : word_t; a, b : integer; expect : status_t) is
    begin
      data_in <= value;
      error_a <= a;
      error_b <= b;
      wait until rising_edge(clk);
      wait until rising_edge(clk);
      wait for 1 ns;
      assert status = expect
        report "status " & status_t'image(status) & " for flips " & integer'image(a)
             & "," & integer'image(b) severity error;
      if expect /= uncorrectable then
        assert data_out = value report "data not recovered" severity error;
      end if;
    end procedure apply;

    variable pattern : word_t := (0 => '1', 3 => '1', others => '0');
  begin
    apply(pattern, -1, -1, clean);
    for bit in 0 to CODE_BITS - 1 loop
      pattern := pattern(pattern'high - 1 downto 0) & (pattern(pattern'high) xor pattern(0));
      apply(pattern, bit, -1, corrected);
    end loop;
    apply(pattern, 1, CODE_BITS - 1, uncorrectable);
    apply(not pattern, 0, 2, uncorrectable);
    finish;
  end process stimulus;
end architecture sim;
