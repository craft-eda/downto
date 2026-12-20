library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_bit.all;
use std.env.finish;
use work.alu_pkg.all;

entity bit_alu_tb is
  generic (WIDTH : positive := 32; SEED : positive := 7);
end entity bit_alu_tb;

architecture sim of bit_alu_tb is
  type hits_t is array (alu_op_t) of natural;

  type coverage_t is protected
    procedure hit(op : alu_op_t);
    impure function count(op : alu_op_t) return natural;
    impure function missing return natural;
  end protected coverage_t;

  type coverage_t is protected body
    variable hits : hits_t := (others => 0);

    procedure hit(op : alu_op_t) is
    begin
      hits(op) := hits(op) + 1;
    end procedure;

    impure function count(op : alu_op_t) return natural is
    begin
      return hits(op);
    end function;

    impure function missing return natural is
      variable n : natural := 0;
    begin
      for op in hits'range loop
        if hits(op) = 0 then
          n := n + 1;
        end if;
      end loop;
      return n;
    end function;
  end protected body coverage_t;

  shared variable coverage : coverage_t;

  procedure check_word is new check_eq generic map (t => bit_vector, image => to_hstring);
  function class_name(c : op_class_t) return string is
  begin
    return op_class_t'image(c);
  end function;

  procedure check_class is new check_eq generic map (t => op_class_t, image => class_name);

  constant SHIFT_WIDTH_OK : boolean := 2 ** 5 >= WIDTH;

  signal clk    : bit := '0';
  signal enable : std_ulogic := '0';
  signal funct  : std_ulogic_vector(3 downto 0) := (others => '0');
  signal a, b   : bit_vector(WIDTH - 1 downto 0) := (others => '0');
  signal result : bit_vector(WIDTH - 1 downto 0);
  signal class  : op_class_t;
  signal zero   : bit;
begin
  assert SHIFT_WIDTH_OK report "shift amount field too narrow" severity failure;

  clk <= not clk after 5 ns;

  dut : entity work.bit_alu
    generic map (WIDTH => WIDTH)
    port map (clk => clk, enable => enable, funct => funct, a => a, b => b,
              result => result, class => class, zero => zero);

  monitor : process (clk) is
  begin
    if clk = '1' and enable = '1' then
      coverage.hit(decode(to_bitvector(funct)));
    end if;
  end process monitor;

  stimulus : process is
    variable state : unsigned(WIDTH - 1 downto 0) := to_unsigned(SEED, WIDTH);
    variable op    : alu_op_t;
    variable x, y  : bit_vector(WIDTH - 1 downto 0);
  begin
    for round in 1 to 4 loop
      op := alu_op_t'low;
      loop
        state := (state rol 7) xor (state srl 3) xor to_unsigned(round, WIDTH);
        x := bit_vector(state);
        y := bit_vector(state ror 11);
        a <= x;
        b <= y;
        funct <= to_stdulogicvector(encode(op));
        enable <= '1';
        wait until clk = '1';
        enable <= '0';
        wait until clk = '1';
        check_word(result, reference(op, x, y), alu_op_t'image(op));
        exit when op = alu_op_t'high;
        op := alu_op_t'rightof(op);
      end loop;
    end loop;
    op := alu_op_t'high;
    while op /= alu_op_t'low loop
      op := alu_op_t'leftof(op);
    end loop;
    funct <= "1111";
    wait for 1 ns;
    check_class(class, illegal, "class of 1111");
    assert coverage.missing = 0 report "uncovered ALU operations" severity error;
    assert coverage.count(op_ror) = 4 severity error;
    finish;
  end process stimulus;
end architecture sim;
