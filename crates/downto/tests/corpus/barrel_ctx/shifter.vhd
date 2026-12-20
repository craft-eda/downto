library base_lib;
context base_lib.base_ctx;

package shift_pkg is
  type shift_op is (OP_SLL, OP_SRL, OP_SLA, OP_SRA, OP_ROL, OP_ROR);
  type shift_op_codes is array (shift_op) of std_ulogic_vector(2 downto 0);
  constant OPCODE : shift_op_codes := (
    OP_SLL => 3B"000", OP_SRL => 3B"001", OP_SLA => 3B"010",
    OP_SRA => 3B"011", OP_ROL => 3B"100", OP_ROR => 3B"101");

  function decode(code : std_ulogic_vector(2 downto 0)) return shift_op;
  -- Reference model built on the predefined bit_vector shift operators.
  function model(op : shift_op; value : bit_vector; amount : natural) return bit_vector;
end package shift_pkg;

package body shift_pkg is
  function decode(code : std_ulogic_vector(2 downto 0)) return shift_op is
  begin
    for op in shift_op loop
      if OPCODE(op) = code then
        return op;
      end if;
    end loop;
    return OP_SLL;
  end function;

  function model(op : shift_op; value : bit_vector; amount : natural) return bit_vector is
  begin
    case op is
      when OP_SLL => return value sll amount;
      when OP_SRL => return value srl amount;
      when OP_SLA => return value sla amount;
      when OP_SRA => return value sra amount;
      when OP_ROL => return value rol amount;
      when OP_ROR => return value ror amount;
    end case;
  end function;
end package body shift_pkg;

context alu_ctx is
  library base_lib;
  context base_lib.base_ctx;
  library alu_lib;
  use alu_lib.shift_pkg.all;
end context alu_ctx;

library base_lib;
context base_lib.base_ctx;
library alu_lib;
use alu_lib.shift_pkg.all;

-- Logarithmic barrel shifter: one mux layer per bit of the shift amount.
entity barrel_shifter is
  generic (WIDTH : positive := 32);
  port (
    \op-code\ : in  std_ulogic_vector(2 downto 0);
    value     : in  std_ulogic_vector(WIDTH - 1 downto 0);
    amount    : in  unsigned(log2_ceil(WIDTH) - 1 downto 0);
    result    : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity barrel_shifter;

architecture rtl of barrel_shifter is
  constant LEVELS : natural := log2_ceil(WIDTH);
  type layer_array is array (0 to LEVELS) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal layer   : layer_array;
  signal op      : shift_op;
  signal \left?\ : boolean;
  signal fill    : std_ulogic;
begin
  op      <= decode(\op-code\);
  \left?\ <= op = OP_SLL or op = OP_SLA or op = OP_ROL;

  -- Shift left by reversing, shifting right, then reversing back.
  layer(0) <= reverse(value) when \left?\ else value;

  with op select fill <=
    value(WIDTH - 1) when OP_SRA,
    value(0)         when OP_SLA,
    '0'              when others;

  stage : for k in 0 to LEVELS - 1 generate
    constant STEP : positive := 2 ** k;
  begin
    process (all) is
      variable shifted : std_ulogic_vector(WIDTH - 1 downto 0);
    begin
      case op is
        when OP_ROL | OP_ROR =>
          shifted := layer(k) ror STEP;
        when others =>
          shifted := layer(k) srl STEP;
          if STEP < WIDTH then
            shifted(WIDTH - 1 downto WIDTH - STEP) := (others => fill);
          else
            shifted := (others => fill);
          end if;
      end case;
      if amount(k) = '1' then
        layer(k + 1) <= shifted;
      else
        layer(k + 1) <= layer(k);
      end if;
    end process;
  end generate stage;

  result <= reverse(layer(LEVELS)) when \left?\ else layer(LEVELS);
end architecture rtl;
