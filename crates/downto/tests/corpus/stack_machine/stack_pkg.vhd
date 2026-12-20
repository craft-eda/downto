package stack_pkg is
  subtype byte is natural range 0 to 255;
  type byte_array is array (natural range <>) of byte;

  constant OP_ADD  : byte := 16#80#;
  constant OP_SUB  : byte := 16#81#;
  constant OP_AND  : byte := 16#82#;
  constant OP_OR   : byte := 16#83#;
  constant OP_XOR  : byte := 16#84#;
  constant OP_MUL  : byte := 16#85#;
  constant OP_DUP  : byte := 16#90#;
  constant OP_DROP : byte := 16#91#;
  constant OP_SWAP : byte := 16#92#;
  constant OP_OVER : byte := 16#93#;
  constant OP_OUT  : byte := 16#E0#;
  constant OP_HALT : byte := 16#FF#;

  function push(value : natural) return byte;
  function jz(target : natural) return byte;
  function jmp(target : natural) return byte;

  -- acc := init; for k in n downto 1 loop acc := acc <op> k; end loop; out acc
  function fold_program(op : byte; init, n : natural) return byte_array;
  function fold_reference(op : byte; init, n : natural; width : positive) return natural;
end package stack_pkg;

package body stack_pkg is
  function push(value : natural) return byte is
  begin
    assert value < 128 report "push immediate out of range" severity failure;
    return value;
  end function;

  function jz(target : natural) return byte is
  begin
    return 16#A0# + target;
  end function;

  function jmp(target : natural) return byte is
  begin
    return 16#C0# + target;
  end function;

  function fold_program(op : byte; init, n : natural) return byte_array is
  begin
    return (
      push(init), push(n),
      OP_DUP, jz(11),
      OP_SWAP, OP_OVER, op, OP_SWAP,
      push(1), OP_SUB, jmp(2),
      OP_DROP, OP_OUT, OP_HALT);
  end function;

  function fold_reference(op : byte; init, n : natural; width : positive) return natural is
    variable acc : natural := init;
  begin
    for k in n downto 1 loop
      case op is
        when OP_ADD => acc := (acc + k) mod 2 ** width;
        when OP_MUL => acc := (acc * k) mod 2 ** width;
        when others => report "unsupported fold operator" severity failure;
      end case;
    end loop;
    return acc;
  end function;
end package body stack_pkg;
