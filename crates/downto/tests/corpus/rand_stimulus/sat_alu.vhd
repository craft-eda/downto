-- A registered saturating ALU on signed operands.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package sat_alu_pkg is
  type alu_op_t is (OP_ADD, OP_SUB, OP_MIN, OP_MAX, OP_AVG, OP_ABSDIFF, OP_NEG, OP_PASS);
  type alu_op_vector is array (natural range <>) of alu_op_t;

  -- Saturate an integer to the range of a signed vector of `width` bits.
  function saturate (value : integer; width : positive) return integer;
  -- Reference model of the ALU on integers.
  function model (op : alu_op_t; a, b : integer; width : positive) return integer;
end package sat_alu_pkg;

package body sat_alu_pkg is
  function saturate (value : integer; width : positive) return integer is
    constant HI : integer := 2 ** (width - 1) - 1;
    constant LO : integer := -2 ** (width - 1);
  begin
    if value > HI then
      return HI;
    elsif value < LO then
      return LO;
    end if;
    return value;
  end function saturate;

  function model (op : alu_op_t; a, b : integer; width : positive) return integer is
  begin
    case op is
      when OP_ADD     => return saturate(a + b, width);
      when OP_SUB     => return saturate(a - b, width);
      when OP_MIN     => return minimum(a, b);
      when OP_MAX     => return maximum(a, b);
      -- Arithmetic shift right rounds toward minus infinity.
      when OP_AVG     =>
        if (a + b) mod 2 = 0 then
          return (a + b) / 2;
        else
          return (a + b - 1) / 2;
        end if;
      when OP_ABSDIFF => return saturate(abs (a - b), width);
      when OP_NEG     => return saturate(-a, width);
      when OP_PASS    => return a;
    end case;
  end function model;
end package body sat_alu_pkg;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.sat_alu_pkg.all;

entity sat_alu is
  generic (WIDTH : positive := 12);
  port (
    clk       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    op        : in  alu_op_t;
    a, b      : in  signed(WIDTH - 1 downto 0);
    out_valid : out std_ulogic := '0';
    result    : out signed(WIDTH - 1 downto 0);
    saturated : out std_ulogic
  );
end entity sat_alu;

architecture rtl of sat_alu is
  constant MAX_POS : signed(WIDTH downto 0) := to_signed(2 ** (WIDTH - 1) - 1, WIDTH + 1);
  constant MAX_NEG : signed(WIDTH downto 0) := to_signed(-2 ** (WIDTH - 1), WIDTH + 1);
begin
  compute : process (clk) is
    variable wide : signed(WIDTH downto 0);
    variable sat  : boolean;
  begin
    if rising_edge(clk) then
      out_valid <= in_valid;
      sat       := false;
      case op is
        when OP_ADD     => wide := resize(a, WIDTH + 1) + resize(b, WIDTH + 1);
        when OP_SUB     => wide := resize(a, WIDTH + 1) - resize(b, WIDTH + 1);
        when OP_MIN     => wide := resize(minimum(a, b), WIDTH + 1);
        when OP_MAX     => wide := resize(maximum(a, b), WIDTH + 1);
        when OP_AVG     => wide := shift_right(resize(a, WIDTH + 1) + resize(b, WIDTH + 1), 1);
        when OP_ABSDIFF => wide := abs (resize(a, WIDTH + 1) - resize(b, WIDTH + 1));
        when OP_NEG     => wide := -resize(a, WIDTH + 1);
        when OP_PASS    => wide := resize(a, WIDTH + 1);
      end case;
      if wide > MAX_POS then
        result <= MAX_POS(WIDTH - 1 downto 0);
        sat    := true;
      elsif wide < MAX_NEG then
        result <= MAX_NEG(WIDTH - 1 downto 0);
        sat    := true;
      else
        result <= wide(WIDTH - 1 downto 0);
      end if;
      saturated <= '1' when sat else '0';
    end if;
  end process compute;
end architecture rtl;
