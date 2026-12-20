library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

-- Multiply-accumulate pipeline: y = (a * b + c) saturated to the output width.
entity mac_pipe is
  generic (
    IN_WIDTH  : positive := 8;
    OUT_WIDTH : positive := 16;
    STAGES    : positive := 3
  );
  port (
    clk     : in  std_ulogic;
    valid_i : in  std_ulogic;
    a, b    : in  signed(IN_WIDTH - 1 downto 0);
    c       : in  signed(OUT_WIDTH - 1 downto 0);
    valid_o : out std_ulogic;
    y       : out signed(OUT_WIDTH - 1 downto 0)
  );
end entity mac_pipe;

architecture rtl of mac_pipe is
  constant FULL : positive := maximum(2 * IN_WIDTH, OUT_WIDTH) + 1;
  type stage_t is record
    value : signed(FULL - 1 downto 0);
    valid : std_ulogic;
  end record;
  type pipe_t is array (1 to STAGES) of stage_t;
  signal pipe : pipe_t := (others => (value => (others => '0'), valid => '0'));

  function saturate(v : signed; width : positive) return signed is
    constant MAX : signed(width - 1 downto 0) := '0' & (width - 2 downto 0 => '1');
    constant MIN : signed(width - 1 downto 0) := not MAX;
  begin
    if v > MAX then
      return MAX;
    elsif v < MIN then
      return MIN;
    end if;
    return resize(v, width);
  end function;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      pipe(1).value <= resize(a * b, FULL) + resize(c, FULL);
      pipe(1).valid <= valid_i;
      for s in 2 to STAGES loop
        pipe(s) <= pipe(s - 1);
      end loop;
    end if;
  end process;

  y       <= saturate(pipe(STAGES).value, OUT_WIDTH);
  valid_o <= pipe(STAGES).valid;
end architecture rtl;
