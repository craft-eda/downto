library ieee;
use ieee.std_logic_1164.all;

package zoo_types_pkg is
  type logic7 is ('U', 'X', '0', '1', 'Z', 'W', '-');
  type logic7_vector is array (natural range <>) of logic7;
  function resolve7(drivers : logic7_vector) return logic7;
  subtype rlogic7 is resolve7 logic7;
  type rlogic7_vector is array (natural range <>) of rlogic7;

  type opcode_t is (nop, load, store, add_op, sub_op, jump);
  type mixed_t is (idle, 'A', busy, 'b');
  type access_mode_t is (read_only, write_only, read_write);

  type reg_index is range 0 to 255;
  type countdown is range 15 downto 0;
  subtype small_index is reg_index range 0 to 15;
  subtype no_index is integer range 1 to 0;
  subtype ascending_byte is integer range 0 to 7;
  subtype descending_byte is integer range 7 downto 0;

  type frequency is range 0 to integer'high
    units
      Hz;
      kHz = 1000 Hz;
      MHz = 1000 kHz;
    end units;
  type distance is range 0 to 1_000_000_000
    units
      nm;
      um = 1000 nm;
      mm = 1000 um;
    end units;
  subtype clock_rate is frequency range 1 MHz to 500 MHz;

  type voltage is range -5.0 to 5.0;
  subtype rail is voltage range 0.0 to 3.3;
  type ratio is range 1.0 downto 0.0;

  type byte is array (7 downto 0) of bit;
  type word_vector is array (natural range <>) of std_ulogic_vector;
  subtype word16_vector is word_vector(open)(15 downto 0);
  type matrix is array (natural range <>, natural range <>) of integer;
  type op_costs is array (opcode_t) of natural;
  type bank_t is array (0 to 3) of word16_vector(0 to 7);
  type countdown_table is array (countdown) of boolean;

  type field_t is record
    name : string;
    lsb  : natural;
    bits : std_ulogic_vector;
  end record;
  type reg_desc_t is record
    info   : field_t;
    mode   : access_mode_t;
    offset : reg_index;
  end record;
  subtype ctrl_desc_t is reg_desc_t(info(name(1 to 4), bits(7 downto 0)));
  type timing_t is record
    clock   : clock_rate;
    trace   : distance;
    supply  : rail;
    derate  : ratio;
  end record;

  type text_ptr is access string;
  type cell_t;
  type cell_ptr is access cell_t;
  type cell_t is record
    value : integer;
    next_cell : cell_ptr;
  end record;
  type int_file is file of integer;

  constant CYCLE_COST : op_costs := (nop => 1, load | store => 3, jump => 2, others => 1);
  constant NO_NAME    : string(1 to 0) := "";
  constant CTRL_REG   : ctrl_desc_t := (info => (name => "CTRL", lsb => 0, bits => x"A5"),
                                       mode => read_write, offset => 16#10#);
  constant BOARD      : timing_t := (clock => 125 MHz, trace => 42 mm + 300 um,
                                     supply => 1.8, derate => 0.85);
  constant IDENTITY3  : matrix(0 to 2, 0 to 2) := ((1, 0, 0), (0, 1, 0), (0, 0, 1));

  function to_logic7(s : std_ulogic) return logic7;
  function trace_delay(d : distance) return time;
  function trace(m : matrix) return integer;
  function sum_list(values : integer_vector) return integer;
  function period_of(f : frequency) return time;
end package zoo_types_pkg;

package body zoo_types_pkg is
  type table_t is array (logic7, logic7) of logic7;
  constant RESOLUTION : table_t := (
    --U   X    0    1    Z    W    -
    ('U', 'U', 'U', 'U', 'U', 'U', 'U'),
    ('U', 'X', 'X', 'X', 'X', 'X', 'X'),
    ('U', 'X', '0', 'X', '0', '0', 'X'),
    ('U', 'X', 'X', '1', '1', '1', 'X'),
    ('U', 'X', '0', '1', 'Z', 'W', 'X'),
    ('U', 'X', '0', '1', 'W', 'W', 'X'),
    ('U', 'X', 'X', 'X', 'X', 'X', 'X'));

  function resolve7(drivers : logic7_vector) return logic7 is
    variable result : logic7 := 'Z';
  begin
    for i in drivers'range loop
      result := RESOLUTION(result, drivers(i));
    end loop;
    return result;
  end function;

  function to_logic7(s : std_ulogic) return logic7 is
  begin
    case s is
      when 'U' => return 'U';
      when 'X' | 'H' | 'L' => return 'X';
      when '0' => return '0';
      when '1' => return '1';
      when 'Z' => return 'Z';
      when 'W' => return 'W';
      when '-' => return '-';
    end case;
  end function;

  function trace_delay(d : distance) return time is
  begin
    return (d / 1 mm) * 7 ps;
  end function;

  function trace(m : matrix) return integer is
    variable acc : integer := 0;
  begin
    for i in m'range(1) loop
      acc := acc + m(i, m'low(2) + i - m'low(1));
    end loop;
    return acc;
  end function;

  function sum_list(values : integer_vector) return integer is
    variable head, cell : cell_ptr := null;
    variable acc : integer := 0;
  begin
    for i in values'reverse_range loop
      head := new cell_t'(value => values(i), next_cell => head);
    end loop;
    while head /= null loop
      cell := head;
      acc := acc + cell.value;
      head := cell.next_cell;
      deallocate(cell);
    end loop;
    return acc;
  end function;

  function period_of(f : frequency) return time is
  begin
    return 1 sec / (f / 1 Hz);
  end function;
end package body zoo_types_pkg;
