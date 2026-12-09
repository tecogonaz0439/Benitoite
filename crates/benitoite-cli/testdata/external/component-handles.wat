(component
  (type $r (resource (rep i32)))
  (core func $new (canon resource.new $r))
  (core func $drop (canon resource.drop $r))
  (core module $m
    (import "r" "new" (func $new (param i32) (result i32)))
    (import "r" "drop" (func $drop (param i32)))
    (global $last (mut i32) (i32.const 0))
    (global $live (mut i32) (i32.const 0))
    (memory (export "memory") 8)
    (func $allocate (export "allocate") (param $n i32) (param $release i32) (result i32)
      local.get $release
      if
        global.get $last call $drop
        global.get $live i32.const 1 i32.sub global.set $live
      end
      block $done
        loop $again
          local.get $n i32.eqz br_if $done
          i32.const 0 call $new global.set $last
          global.get $live i32.const 1 i32.add global.set $live
          local.get $n i32.const 1 i32.sub local.set $n
          br $again
        end
      end
      global.get $live)
    ;; n 個をゲストに保持し、もう一つをホストに返す。
    (func (export "make") (param $n i32) (result i32)
      local.get $n i32.const 0 call $allocate drop
      i32.const 42 call $new)
    (func (export "read") (param $rep i32) (result i32)
      local.get $rep)
    ;; n 個のハンドルを同時に作り、すべて落とす。落とした枠は 51 では数に残る。
    (func (export "churn") (param $n i32)
      (local $i i32)
      block $created
        loop $create
          local.get $i local.get $n i32.ge_u br_if $created
          local.get $i i32.const 4 i32.mul
          i32.const 0 call $new
          i32.store
          local.get $i i32.const 1 i32.add local.set $i
          br $create
        end
      end
      i32.const 0 local.set $i
      block $dropped
        loop $drop
          local.get $i local.get $n i32.ge_u br_if $dropped
          local.get $i i32.const 4 i32.mul i32.load call $drop
          local.get $i i32.const 1 i32.add local.set $i
          br $drop
        end
      end))
  (core instance $r (export "new" (func $new)) (export "drop" (func $drop)))
  (core instance $i (instantiate $m (with "r" (instance $r))))
  (func (export "allocate") (param "n" u32) (param "release" bool) (result u32)
    (canon lift (core func $i "allocate")))
  (export $handle "handle" (type $r))
  (func (export "make") (param "n" u32) (result (own $handle))
    (canon lift (core func $i "make")))
  (func (export "read") (param "handle" (borrow $handle)) (result u32)
    (canon lift (core func $i "read")))
  (func (export "churn") (param "n" u32)
    (canon lift (core func $i "churn"))))
