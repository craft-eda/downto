library ieee;
use ieee.std_logic_1164.all;
use work.crc_pkg.all;

-- One data word per cycle through a precomputed GF(2) transition matrix.
entity crc_gen is
  generic (
    POLY        : std_ulogic_vector;
    INIT        : std_ulogic_vector;
    XOROUT      : std_ulogic_vector;
    REFLECTED   : boolean  := false;
    DATA_WIDTH  : positive := 8
  );
  port (
    clk   : in  std_ulogic;
    start : in  std_ulogic;
    valid : in  std_ulogic;
    data  : in  std_ulogic_vector(DATA_WIDTH - 1 downto 0);
    crc   : out std_ulogic_vector(POLY'length - 1 downto 0)
  );
end entity crc_gen;

architecture parallel of crc_gen is
  constant N      : positive := POLY'length;
  constant MATRIX : bit_matrix := transition_matrix(POLY, DATA_WIDTH);
  constant SEED   : std_ulogic_vector(N - 1 downto 0) := INIT;

  signal state, next_state : std_ulogic_vector(N - 1 downto 0);
  signal word : std_ulogic_vector(DATA_WIDTH - 1 downto 0);
begin
  assert DATA_WIDTH mod 8 = 0 or not REFLECTED
    report "reflected CRCs consume whole bytes" severity failure;

  -- Reflected CRCs take each byte least significant bit first.
  bytes : for b in 0 to DATA_WIDTH / 8 - 1 generate
    word(8 * b + 7 downto 8 * b) <= reflect(data(8 * b + 7 downto 8 * b)) when REFLECTED
                                    else data(8 * b + 7 downto 8 * b);
  end generate bytes;
  tail : if DATA_WIDTH mod 8 /= 0 generate
    word(DATA_WIDTH - 1 downto DATA_WIDTH - DATA_WIDTH mod 8) <=
      data(DATA_WIDTH - 1 downto DATA_WIDTH - DATA_WIDTH mod 8);
  end generate tail;

  rows : for i in 0 to N - 1 generate
    constant ROW : std_ulogic_vector(N + DATA_WIDTH - 1 downto 0) := matrix_row(MATRIX, i);
  begin
    next_state(i) <= xor (ROW and (word & state));
  end generate rows;

  update : process (clk) is
  begin
    if rising_edge(clk) then
      if start = '1' then
        state <= SEED;
      elsif valid = '1' then
        state <= next_state;
      end if;
    end if;
  end process update;

  crc <= reflect(state) xor XOROUT when REFLECTED else state xor XOROUT;
end architecture parallel;
