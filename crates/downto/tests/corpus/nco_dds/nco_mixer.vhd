-- Complex down-conversion of a real input by an NCO: I = x * cos, Q = -x * sin,
-- rounded back to the input width.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library synth_lib;

entity nco_mixer is
  generic (
    DATA_BITS : positive := 12;
    AMP_BITS  : positive := 14;
    ADDR_BITS : positive := 8
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    fcw      : in  unsigned(31 downto 0);
    x        : in  signed(DATA_BITS - 1 downto 0);
    x_valid  : in  std_ulogic;
    i_out    : out signed(DATA_BITS - 1 downto 0);
    q_out    : out signed(DATA_BITS - 1 downto 0);
    lo_sin   : out signed(AMP_BITS - 1 downto 0);
    lo_cos   : out signed(AMP_BITS - 1 downto 0);
    iq_valid : out std_ulogic
  );
end entity nco_mixer;

architecture rtl of nco_mixer is
  signal sine, cosine : signed(AMP_BITS - 1 downto 0);
  signal lo_valid     : std_ulogic;
  signal x_d1, x_d2   : signed(DATA_BITS - 1 downto 0) := (others => '0');

  function scale(p : signed) return signed is
    constant SHIFT : natural := AMP_BITS - 1;
  begin
    return resize(shift_right(p + to_signed(2 ** (SHIFT - 1), p'length), SHIFT), DATA_BITS);
  end function scale;
begin
  lo : entity synth_lib.nco_core
    generic map (ACC_BITS => 32, ADDR_BITS => ADDR_BITS, AMP_BITS => AMP_BITS)
    port map (clk => clk, rst => rst, enable => x_valid, fcw => fcw,
              offset => (others => '0'), out_valid => lo_valid, phase_out => open,
              sine => sine, cosine => cosine);

  align : process (clk) is
  begin
    if rising_edge(clk) then
      x_d1 <= x;
      x_d2 <= x_d1;
    end if;
  end process align;

  mix : process (clk) is
  begin
    if rising_edge(clk) then
      iq_valid <= lo_valid;
      i_out    <= scale(x_d2 * cosine);
      q_out    <= scale(-(x_d2 * sine));
      lo_sin   <= sine;
      lo_cos   <= cosine;
    end if;
  end process mix;
end architecture rtl;
