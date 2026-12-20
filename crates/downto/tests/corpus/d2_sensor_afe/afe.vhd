library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.afe_pkg.all;

entity afe is
  generic (
    CHANNELS   : positive := 4;
    BITS       : positive := 12;
    FULL_SCALE : voltage  := 2500 mV;
    STALE      : time     := 200 ns
  );
  port (
    clk       : in  std_ulogic;
    enable    : in  std_ulogic;
    mode_bits : in  std_ulogic_vector(2 downto 0);
    samples   : in  sample_array(0 to CHANNELS - 1)(BITS - 1 downto 0);
    corrected : out sample_array(0 to CHANNELS - 1)(BITS - 1 downto 0);
    die_temp  : out real;
    stale_in  : out boolean;
    updates   : out natural
  );
end entity afe;

architecture rtl of afe is
  subtype raw_t is samples'element;
  constant CAL : calibration_table := default_calibration(CHANNELS);
  constant TEMP_LIMIT : real := real(rated_temp'high);

  signal mode  : channel_mode;
  signal count : natural := 0;
begin
  assert raw_t'length = BITS severity failure;
  assert rated_temp'base'low = celsius'low severity failure;
  assert channel_mode'rightof(OFF) = SINGLE_ENDED and channel_mode'leftof(THERMAL) = DIFFERENTIAL
    severity failure;
  assert to_code(FULL_SCALE, FULL_SCALE, BITS) = to_signed(2 ** (BITS - 1) - 1, BITS)
    report "full-scale code" severity failure;

  with mode_bits select? mode <=
    OFF          when "0--",
    SINGLE_ENDED when "100",
    DIFFERENTIAL when "101",
    THERMAL      when "11-",
    OFF          when others;

  correct : process (clk) is
    variable acc    : samples'subtype;
    variable scaled : real;
  begin
    if rising_edge(clk) then
      if ?? enable then
        for ch in samples'range loop
          case mode is
            when OFF =>
              acc(ch) := (others => '0');
            when DIFFERENTIAL =>
              acc(ch) := samples(ch) - samples((ch + 1) mod CHANNELS);
            when others =>
              scaled := real(to_integer(samples(ch) - resize(CAL(ch).offset, BITS))) * real(CAL(ch).scale);
              scaled := minimum(maximum(scaled, -(2.0 ** (BITS - 1))), 2.0 ** (BITS - 1) - 1.0);
              acc(ch) := to_signed(integer(scaled), BITS);
          end case;
        end loop;
        corrected <= acc;
        if mode = THERMAL then
          die_temp <= minimum(real(thermal(code_to_uv(samples(0), FULL_SCALE))), TEMP_LIMIT);
        end if;
      end if;
    end if;
  end process correct;

  count_updates : process is
  begin
    wait on samples'transaction;
    count <= count + 1;
  end process count_updates;

  stale_in <= samples'quiet(STALE);
  updates  <= count;
end architecture rtl;
