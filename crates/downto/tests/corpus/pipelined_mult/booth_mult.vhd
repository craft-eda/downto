library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.booth_pkg.all;

-- Signed radix-4 Booth multiplier with the digits spread over LATENCY stages.
entity booth_mult is
  generic (
    WIDTH     : positive := 16;
    LATENCY   : positive := 3;
    TAG_WIDTH : positive := 4
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    in_tag    : in  std_ulogic_vector(TAG_WIDTH - 1 downto 0);
    a, b      : in  signed(WIDTH - 1 downto 0);
    out_valid : out std_ulogic;
    out_tag   : out std_ulogic_vector(TAG_WIDTH - 1 downto 0);
    product   : out signed(2 * WIDTH - 1 downto 0)
  );
end entity booth_mult;

architecture pipelined of booth_mult is
  constant DIGITS : positive := digit_count(WIDTH);
  constant PER_STAGE : positive := digits_per_stage(WIDTH, LATENCY);

  subtype stage_c is stage_t(
    tag(TAG_WIDTH - 1 downto 0),
    a(WIDTH - 1 downto 0),
    b(WIDTH - 1 downto 0),
    acc(2 * WIDTH - 1 downto 0)
  );

  signal pipe : stage_array(0 to LATENCY)(
    tag(TAG_WIDTH - 1 downto 0),
    a(WIDTH - 1 downto 0),
    b(WIDTH - 1 downto 0),
    acc(2 * WIDTH - 1 downto 0)
  );
begin
  assert (LATENCY - 1) * PER_STAGE < DIGITS
    report "LATENCY " & integer'image(LATENCY) & " leaves empty stages for "
         & integer'image(DIGITS) & " Booth digits" severity warning;

  pipe(0) <= (valid => in_valid, tag => in_tag, a => a, b => b, acc => (others => '0'));

  stages : for s in 0 to LATENCY - 1 generate
    constant FIRST : natural := s * PER_STAGE;
    constant LAST  : integer := minimum(FIRST + PER_STAGE, DIGITS) - 1;
  begin
    step : process (clk) is
      variable next_stage : stage_c;
    begin
      if rising_edge(clk) then
        next_stage := pipe(s);
        for j in FIRST to LAST loop
          next_stage.acc := next_stage.acc
                            + partial_product(next_stage.a, digit(next_stage.b, j), j, 2 * WIDTH);
        end loop;
        if rst = '1' then
          next_stage.valid := '0';
        end if;
        pipe(s + 1) <= next_stage;
      end if;
    end process step;
  end generate stages;

  out_valid <= pipe(LATENCY).valid;
  out_tag   <= pipe(LATENCY).tag;
  product   <= pipe(LATENCY).acc;
end architecture pipelined;
