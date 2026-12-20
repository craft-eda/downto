library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.gen_pkg.all;

entity rotator is
  generic (
    WIDTH    : positive := 16;
    KIND     : shifter_kind := LOGARITHMIC;
    PIPELINE : natural := 0
  );
  port (
    clk    : in  std_ulogic;
    data   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    amount : in  unsigned(clog2(WIDTH) - 1 downto 0);
    result : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity rotator;

architecture rtl of rotator is
  constant STAGES : natural := clog2(WIDTH);
  subtype word is std_ulogic_vector(WIDTH - 1 downto 0);
  type level_array is array (0 to STAGES) of word;
  signal levels  : level_array;
  signal rotated : word;
begin
  impl : case KIND generate
    when log_impl : LOGARITHMIC =>
      levels(0) <= data;
      level : for s in 0 to STAGES - 1 generate
        bits : for b in 0 to WIDTH - 1 generate
          levels(s + 1)(b) <= levels(s)((b - 2 ** s) mod WIDTH) when amount(s) = '1' else levels(s)(b);
        end generate bits;
      end generate level;
      rotated <= levels(STAGES);

    when mux_impl : BARREL =>
      select_amount : process (all) is
      begin
        rotated <= data;
        for k in 1 to WIDTH - 1 loop
          if to_integer(amount) = k then
            rotated <= data(WIDTH - 1 - k downto 0) & data(WIDTH - 1 downto WIDTH - k);
          end if;
        end loop;
      end process select_amount;

    when others =>
      rotated <= data;
  end generate impl;

  out_stage : if direct : PIPELINE = 0 generate
    result <= rotated;
  elsif single : PIPELINE = 1 generate
    result <= rotated when rising_edge(clk);
  else deep : generate
    type pipe_array is array (1 to PIPELINE) of word;
    signal pipe : pipe_array;
  begin
    pipe(1) <= rotated when rising_edge(clk);
    shift : for i in 2 to PIPELINE generate
      pipe(i) <= pipe(i - 1) when rising_edge(clk);
    end generate shift;
    result <= pipe(PIPELINE);
  end generate out_stage;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.gen_pkg.all;

entity lane_array is
  generic (
    LANES      : positive := 5;
    BASE_WIDTH : positive := 4
  );
  port (
    clk      : in  std_ulogic;
    data_in  : in  std_ulogic_vector(total_width(LANES, BASE_WIDTH) - 1 downto 0);
    amount   : in  unsigned(7 downto 0);
    data_out : out std_ulogic_vector(total_width(LANES, BASE_WIDTH) - 1 downto 0);
    checksum : out std_ulogic
  );
end entity lane_array;

architecture structural of lane_array is
  signal lane_parity : std_ulogic_vector(0 to LANES - 1);
begin
  lane : for i in 0 to LANES - 1 generate
    constant W  : positive := lane_width(i, BASE_WIDTH);
    constant LO : natural  := lane_offset(i, BASE_WIDTH);
    constant HI : natural  := LO + W - 1;
  begin
    unit : entity work.rotator
      generic map (WIDTH => W, KIND => kind_for(i), PIPELINE => i mod 3)
      port map (
        clk    => clk,
        data   => data_in(HI downto LO),
        amount => amount(clog2(W) - 1 downto 0),
        result => data_out(HI downto LO)
      );

    parity : if i mod 2 = 0 generate
      lane_parity(i) <= xor data_in(HI downto LO);
    else generate
      lane_parity(i) <= not (xor data_in(HI downto LO));
    end generate parity;
  end generate lane;

  multi : if LANES > 1 generate
    checksum <= xor lane_parity;
  else generate
    checksum <= lane_parity(0);
  end generate multi;
end architecture structural;
