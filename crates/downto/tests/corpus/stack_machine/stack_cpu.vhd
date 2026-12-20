library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.stack_pkg.all;

entity stack_cpu is
  generic (
    DATA_WIDTH  : positive := 16;
    STACK_DEPTH : positive := 8;
    PROGRAM     : byte_array := fold_program(OP_ADD, 0, 10)
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    out_valid : out std_ulogic;
    out_data  : out unsigned(DATA_WIDTH - 1 downto 0);
    halted    : out std_ulogic;
    fault     : out std_ulogic
  );
end entity stack_cpu;

architecture behavioural of stack_cpu is
  constant ROM : byte_array(0 to PROGRAM'length - 1) := PROGRAM;
  subtype data_t is unsigned(DATA_WIDTH - 1 downto 0);
  type stack_t is array (0 to STACK_DEPTH - 1) of data_t;
  subtype pc_t is natural range 0 to ROM'high;
  type state_t is (RUNNING, STOPPED, FAULTED);
begin
  execute : process (clk) is
    variable stack : stack_t;
    variable sp    : natural range 0 to STACK_DEPTH;
    variable pc    : pc_t;
    variable state : state_t;
    variable op    : byte;
    variable a, b  : data_t;

    procedure fail is
    begin
      state := FAULTED;
    end procedure;

    procedure push_value(value : data_t) is
    begin
      if sp = STACK_DEPTH then
        fail;
      else
        stack(sp) := value;
        sp := sp + 1;
      end if;
    end procedure;

    procedure pop_value(value : out data_t) is
    begin
      if sp = 0 then
        fail;
        value := (others => '0');
      else
        sp := sp - 1;
        value := stack(sp);
      end if;
    end procedure;

    procedure jump(target : natural) is
    begin
      if target > ROM'high then
        fail;
      else
        pc := target;
      end if;
    end procedure;
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      if rst = '1' then
        sp    := 0;
        pc    := 0;
        state := RUNNING;
      elsif state = RUNNING then
        op := ROM(pc);
        if pc = ROM'high then
          state := STOPPED;
        else
          pc := pc + 1;
        end if;
        case op is
          when 0 to 127 =>
            push_value(to_unsigned(op, DATA_WIDTH));
          when OP_ADD | OP_SUB | OP_AND | OP_OR | OP_XOR | OP_MUL =>
            pop_value(b);
            pop_value(a);
            case op is
              when OP_ADD => push_value(a + b);
              when OP_SUB => push_value(a - b);
              when OP_AND => push_value(a and b);
              when OP_OR  => push_value(a or b);
              when OP_XOR => push_value(a xor b);
              when others => push_value(resize(a * b, DATA_WIDTH));
            end case;
          when OP_DUP =>
            pop_value(a);
            push_value(a);
            push_value(a);
          when OP_DROP =>
            pop_value(a);
          when OP_SWAP =>
            pop_value(b);
            pop_value(a);
            push_value(b);
            push_value(a);
          when OP_OVER =>
            pop_value(b);
            pop_value(a);
            push_value(a);
            push_value(b);
            push_value(a);
          when 16#A0# to 16#BF# =>
            pop_value(a);
            if a = 0 then
              jump(op - 16#A0#);
            end if;
          when 16#C0# to 16#DF# =>
            jump(op - 16#C0#);
          when OP_OUT =>
            pop_value(a);
            out_data  <= a;
            out_valid <= '1';
          when OP_HALT =>
            state := STOPPED;
          when others =>
            fail;
        end case;
      end if;
      halted <= '1' when state /= RUNNING else '0';
      fault  <= '1' when state = FAULTED else '0';
    end if;
  end process execute;
end architecture behavioural;
