library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.fft_pkg.all;

entity twiddle_rom is
  generic (
    POINTS : positive := 16;
    BITS   : positive := COEF_BITS
  );
  port (
    clk  : in  std_ulogic;
    addr : in  unsigned(log2(POINTS) - 2 downto 0);
    coef : out coef_t(re(BITS - 1 downto 0), im(BITS - 1 downto 0))
  );
begin
  assert 2 ** log2(POINTS) = POINTS and POINTS >= 4
    report "POINTS must be a power of two of at least 4" severity failure;
end entity twiddle_rom;

architecture rtl of twiddle_rom is
  constant ROM : coef_array := make_twiddles(POINTS, BITS);
begin
  read : process (clk) is
  begin
    if rising_edge(clk) then
      coef <= ROM(to_integer(addr));
    end if;
  end process read;
end architecture rtl;
