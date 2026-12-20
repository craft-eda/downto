library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.secded_pkg.all;

entity secded_encoder is
  generic (DATA_WIDTH : positive := 32);
  port (
    clk  : in  std_ulogic;
    data : in  std_ulogic_vector(DATA_WIDTH - 1 downto 0);
    code : out std_ulogic_vector(0 to code_width(DATA_WIDTH) - 1)
  );
end entity secded_encoder;

architecture rtl of secded_encoder is
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      code <= encode(data);
    end if;
  end process;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.secded_pkg.all;

entity secded_decoder is
  generic (DATA_WIDTH : positive := 32);
  port (
    clk      : in  std_ulogic;
    code     : in  std_ulogic_vector(0 to code_width(DATA_WIDTH) - 1);
    data     : out std_ulogic_vector(DATA_WIDTH - 1 downto 0);
    syndrome : out unsigned(check_bits(DATA_WIDTH) - 1 downto 0);
    status   : out status_t
  );
end entity secded_decoder;

architecture rtl of secded_decoder is
  constant R     : positive := check_bits(DATA_WIDTH);
  constant N     : positive := DATA_WIDTH + R;
  constant MASKS : mask_array(0 to R - 1)(0 to N) := parity_masks(DATA_WIDTH);

  signal s       : unsigned(R - 1 downto 0);
  signal overall : std_ulogic;
begin
  syndrome_bits : for p in 0 to R - 1 generate
    s(p) <= xor (code and MASKS(p));
  end generate syndrome_bits;
  overall <= xor code;

  correct : process (clk) is
    variable fixed : std_ulogic_vector(code'range);
    variable flip  : natural range 0 to 2 ** R - 1;
  begin
    if rising_edge(clk) then
      fixed := code;
      flip := to_integer(s);
      if overall = '1' then
        if flip <= N then
          fixed(flip) := not fixed(flip);
          status <= corrected;
        else
          status <= uncorrectable;
        end if;
      elsif flip /= 0 then
        status <= uncorrectable;
      else
        status <= clean;
      end if;
      data <= gather(fixed, DATA_WIDTH);
      syndrome <= s;
    end if;
  end process correct;
end architecture rtl;
