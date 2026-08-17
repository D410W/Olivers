macro_rules! impl_op {
  // specifying output, 6 elements
  // 4 possible combinations of '&' or 'not &'
  ($trait:ident, $method:ident, $first:ty, $second:ty, $output:ty, $result:expr) => {
    impl std::ops::$trait<$second> for $first {
      type Output = $output;
      #[inline(always)]
      fn $method(self, rhs: $second) -> $output {
        ($result)(self, rhs)
      }
    }
  };
  ($trait:ident, $method:ident, &$first:ty, &$second:ty, $output:ty, $result:expr) => {
    impl<'a, 'b> std::ops::$trait<&'b $second> for &'a $first {
      type Output = $output;
      #[inline(always)]
      fn $method(self, rhs: &'b $second) -> $output {
        ($result)(self, rhs)
      }
    }
  };
  ($trait:ident, $method:ident, &$first:ty, $second:ty, $output:ty, $result:expr) => {
    impl<'a> std::ops::$trait<$second> for &'a $first {
      type Output = $output;
      #[inline(always)]
      fn $method(self, rhs: $second) -> $output {
        ($result)(self, rhs)
      }
    }
  };
  ($trait:ident, $method:ident, $first:ty, &$second:ty, $output:ty, $result:expr) => {
    impl<'b> std::ops::$trait<&'b $second> for $first {
      type Output = $output;
      #[inline(always)]
      fn $method(self, rhs: &'b $second) -> $output {
        ($result)(self, rhs)
      }
    }
  };
  // no output, 5 elements
  ($trait:ident, $method:ident, $first:ty, $second:ty, $result:expr) => {
    impl std::ops::$trait<$second> for $first {
      #[inline(always)]
      fn $method(&mut self, rhs: $second) {
        ($result)(self, rhs)
      }
    }
  };
}

macro_rules! impl_vec2_binary_op {
  ($first:ident, $trait:ident, $method:ident, $op:tt) => {
    // Vec2f + Vec2f
    impl_op!($trait, $method, $first, $first, $first, |lhs: $first, rhs: $first| { $first{ x: lhs.x $op rhs.x, y: lhs.y $op rhs.y } });

    // $first + &$first
    impl_op!($trait, $method, $first, &$first, $first, |lhs: $first, rhs: &$first| { $first{ x: lhs.x $op rhs.x, y: lhs.y $op rhs.y } });

    // &$first + $first
    impl_op!($trait, $method, &$first, $first, $first, |lhs: &$first, rhs: $first| { $first{ x: lhs.x $op rhs.x, y: lhs.y $op rhs.y } });

    // &$first + &$first
    impl_op!($trait, $method, &$first, &$first, $first, |lhs: &$first, rhs: &$first| { { $first{ x: lhs.x $op rhs.x, y: lhs.y $op rhs.y } } });
  };
}

pub(super) use { impl_op, impl_vec2_binary_op };
