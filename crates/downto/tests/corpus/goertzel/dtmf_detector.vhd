-- DTMF detector: eight Goertzel bins over blocks of BLOCK_LEN samples, then
-- a decision that picks the strongest row and column tone and requires each
-- to dominate its group and to exceed an absolute threshold.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library tone_lib;
use tone_lib.dtmf_pkg.all;

entity dtmf_detector is
  generic (
    BLOCK_LEN : positive := 205;
    DATA_BITS : positive := 12;
    THRESHOLD : natural := 1_000_000   -- minimum power, in units of 2**16
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    x         : in  signed(DATA_BITS - 1 downto 0);
    key_valid : out std_ulogic;
    key       : out character;
    detected  : out boolean;
    powers    : out power_array(0 to 7)
  );
end entity dtmf_detector;

architecture rtl of dtmf_detector is
  signal count     : natural range 0 to BLOCK_LEN - 1 := 0;
  signal last      : std_ulogic;
  signal pv        : std_ulogic_vector(0 to 7);
  signal bin_power : power_array(0 to 7);
begin
  last <= '1' when count = BLOCK_LEN - 1 else '0';

  counter : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        count <= 0;
      elsif in_valid = '1' then
        count <= 0 when count = BLOCK_LEN - 1 else count + 1;
      end if;
    end if;
  end process counter;

  groups : for g in tone_group generate
    bins : for t in tone_index generate
      constant SLOT : natural := tone_group'pos(g) * 4 + t;
    begin
      bin : entity tone_lib.goertzel_bin
        generic map (COEF => coefficient(TONES(g, t), BLOCK_LEN), DATA_BITS => DATA_BITS)
        port map (clk => clk, rst => rst, in_valid => in_valid, last => last, x => x,
                  power_valid => pv(SLOT), power => bin_power(SLOT));
    end generate bins;
  end generate groups;

  powers <= bin_power;

  decide : process (clk) is
    variable best     : integer_vector(0 to 1);
    variable dominant : boolean;
    variable p        : power_t;
    constant LIMIT    : power_t := shift_left(to_signed(THRESHOLD, 64), 16);
  begin
    if rising_edge(clk) then
      key_valid <= '0';
      if rst = '1' then
        detected <= false;
      elsif pv(0) = '1' then
        dominant := true;
        for g in 0 to 1 loop
          best(g) := 0;
          for t in 1 to 3 loop
            if bin_power(4 * g + t) > bin_power(4 * g + best(g)) then
              best(g) := t;
            end if;
          end loop;
          p := bin_power(4 * g + best(g));
          dominant := dominant and p > LIMIT;
          for t in 0 to 3 loop
            next when t = best(g);
            -- The winner must be at least eight times any other tone of its group.
            dominant := dominant and shift_right(p, 3) > bin_power(4 * g + t);
          end loop;
        end loop;
        key_valid <= '1';
        detected  <= dominant;
        key       <= KEYPAD(best(0), best(1)) when dominant else ' ';
      end if;
    end if;
  end process decide;
end architecture rtl;
