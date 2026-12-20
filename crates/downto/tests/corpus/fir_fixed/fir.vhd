library ieee;
use ieee.std_logic_1164.all;
use ieee.fixed_pkg.all;
use work.fir_pkg.all;

entity fir is
  generic (
    TAPS      : positive := 15;
    CUTOFF    : real     := 0.2;
    DATA_INT  : natural  := 0;
    DATA_FRAC : natural  := 11
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    valid_in  : in  std_ulogic;
    din       : in  sfixed(DATA_INT downto -DATA_FRAC);
    valid_out : out std_ulogic;
    dout      : out sfixed(DATA_INT downto -DATA_FRAC)
  );
end entity fir;

architecture transposed of fir is
  constant COEFS : coef_array(0 to TAPS - 1) := lowpass(TAPS, CUTOFF);
  constant DC_GAIN : real := gain(COEFS);

  subtype prod_t is sfixed(DATA_INT + COEF_INT + 1 downto -(DATA_FRAC + COEF_FRAC));
  subtype acc_t is sfixed(prod_t'high + guard_bits(TAPS) downto prod_t'low);
  type acc_array is array (0 to TAPS - 1) of acc_t;

  signal acc : acc_array;
begin
  assert abs (DC_GAIN - 1.0) < 0.01
    report "quantised DC gain drifted to " & real'image(DC_GAIN) severity warning;

  taps_gen : for i in acc'range generate
    stage : if last : i = TAPS - 1 generate
      process (clk) is
      begin
        if rising_edge(clk) then
          if rst = '1' then
            acc(i) <= (others => '0');
          elsif valid_in = '1' then
            acc(i) <= resize(din * COEFS(i), acc_t'high, acc_t'low);
          end if;
        end if;
      end process;
    else inner : generate
      process (clk) is
      begin
        if rising_edge(clk) then
          if rst = '1' then
            acc(i) <= (others => '0');
          elsif valid_in = '1' then
            acc(i) <= resize(acc(i + 1) + din * COEFS(i), acc_t'high, acc_t'low);
          end if;
        end if;
      end process;
    end generate stage;
  end generate taps_gen;

  output : process (clk) is
  begin
    if rising_edge(clk) then
      valid_out <= valid_in and not rst;
    end if;
  end process output;

  dout <= resize(acc(0), DATA_INT, -DATA_FRAC);
end architecture transposed;
