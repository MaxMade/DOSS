; ModuleID = 'jitty_net_ipv6_generate_flow_label/test.c'
source_filename = "jitty_net_ipv6_generate_flow_label/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@.str = private unnamed_addr constant [10 x i8] c"flow != 0\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [42 x i8] c"jitty_net_ipv6_generate_flow_label/test.c\00", align 1, !dbg !7
@__PRETTY_FUNCTION__.net_ipv6_generate_flow_label = private unnamed_addr constant [44 x i8] c"uint32_t net_ipv6_generate_flow_label(void)\00", align 1, !dbg !12

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @rand() #0 !dbg !34 {
  ret i32 0, !dbg !36
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i64 @hw_timestamp() #0 !dbg !37 {
  ret i64 -1, !dbg !43
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @net_ipv6_generate_flow_label() #0 !dbg !44 {
  %1 = alloca i32, align 4
  call void @llvm.dbg.declare(metadata ptr %1, metadata !46, metadata !DIExpression()), !dbg !47
  %2 = call i32 @rand(), !dbg !48
  %3 = call i64 @hw_timestamp(), !dbg !49
  %4 = trunc i64 %3 to i32, !dbg !50
  %5 = xor i32 %2, %4, !dbg !51
  %6 = urem i32 %5, 1048575, !dbg !52
  %7 = add i32 %6, 1, !dbg !53
  store i32 %7, ptr %1, align 4, !dbg !47
  %8 = load i32, ptr %1, align 4, !dbg !54
  %9 = icmp ne i32 %8, 0, !dbg !54
  br i1 %9, label %10, label %11, !dbg !57

10:                                               ; preds = %0
  br label %12, !dbg !57

11:                                               ; preds = %0
  call void @__assert_fail(ptr noundef @.str, ptr noundef @.str.1, i32 noundef 20, ptr noundef @__PRETTY_FUNCTION__.net_ipv6_generate_flow_label) #3, !dbg !54
  unreachable, !dbg !54

12:                                               ; preds = %10
  %13 = load i32, ptr %1, align 4, !dbg !58
  ret i32 %13, !dbg !59
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: cold noreturn nounwind
declare void @__assert_fail(ptr noundef, ptr noundef, i32 noundef, ptr noundef) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !60 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !66, metadata !DIExpression()), !dbg !67
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !68, metadata !DIExpression()), !dbg !69
  %6 = call i32 @net_ipv6_generate_flow_label(), !dbg !70
  ret i32 %6, !dbg !71
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { cold noreturn nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { cold noreturn nounwind }

!llvm.dbg.cu = !{!18}
!llvm.module.flags = !{!26, !27, !28, !29, !30, !31, !32}
!llvm.ident = !{!33}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 20, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "jitty_net_ipv6_generate_flow_label/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "f0443482c9c9c394640df415ce125c4b")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 80, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 10)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 20, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 336, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 42)
!12 = !DIGlobalVariableExpression(var: !13, expr: !DIExpression())
!13 = distinct !DIGlobalVariable(scope: null, file: !2, line: 20, type: !14, isLocal: true, isDefinition: true)
!14 = !DICompositeType(tag: DW_TAG_array_type, baseType: !15, size: 352, elements: !16)
!15 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!16 = !{!17}
!17 = !DISubrange(count: 44)
!18 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !19, globals: !25, splitDebugInlining: false, nameTableKind: None)
!19 = !{!20}
!20 = !DIDerivedType(tag: DW_TAG_typedef, name: "uint32_t", file: !21, line: 26, baseType: !22)
!21 = !DIFile(filename: "/usr/include/bits/stdint-uintn.h", directory: "", checksumkind: CSK_MD5, checksum: "ec277c3090dac8ed1009245094b87678")
!22 = !DIDerivedType(tag: DW_TAG_typedef, name: "__uint32_t", file: !23, line: 42, baseType: !24)
!23 = !DIFile(filename: "/usr/include/bits/types.h", directory: "", checksumkind: CSK_MD5, checksum: "bcb6d4a34cad6d89d16a897638e8f5b7")
!24 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!25 = !{!0, !7, !12}
!26 = !{i32 7, !"Dwarf Version", i32 5}
!27 = !{i32 2, !"Debug Info Version", i32 3}
!28 = !{i32 1, !"wchar_size", i32 4}
!29 = !{i32 8, !"PIC Level", i32 2}
!30 = !{i32 7, !"PIE Level", i32 2}
!31 = !{i32 7, !"uwtable", i32 2}
!32 = !{i32 7, !"frame-pointer", i32 2}
!33 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!34 = distinct !DISubprogram(name: "rand", scope: !2, file: !2, line: 5, type: !35, scopeLine: 6, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !18)
!35 = !DISubroutineType(types: !19)
!36 = !DILocation(line: 7, column: 2, scope: !34)
!37 = distinct !DISubprogram(name: "hw_timestamp", scope: !2, file: !2, line: 11, type: !38, scopeLine: 12, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !18)
!38 = !DISubroutineType(types: !39)
!39 = !{!40}
!40 = !DIDerivedType(tag: DW_TAG_typedef, name: "uint64_t", file: !21, line: 27, baseType: !41)
!41 = !DIDerivedType(tag: DW_TAG_typedef, name: "__uint64_t", file: !23, line: 45, baseType: !42)
!42 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!43 = !DILocation(line: 13, column: 2, scope: !37)
!44 = distinct !DISubprogram(name: "net_ipv6_generate_flow_label", scope: !2, file: !2, line: 17, type: !35, scopeLine: 18, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !18, retainedNodes: !45)
!45 = !{}
!46 = !DILocalVariable(name: "flow", scope: !44, file: !2, line: 19, type: !20)
!47 = !DILocation(line: 19, column: 11, scope: !44)
!48 = !DILocation(line: 19, column: 19, scope: !44)
!49 = !DILocation(line: 19, column: 39, scope: !44)
!50 = !DILocation(line: 19, column: 28, scope: !44)
!51 = !DILocation(line: 19, column: 26, scope: !44)
!52 = !DILocation(line: 19, column: 55, scope: !44)
!53 = !DILocation(line: 19, column: 65, scope: !44)
!54 = !DILocation(line: 20, column: 2, scope: !55)
!55 = distinct !DILexicalBlock(scope: !56, file: !2, line: 20, column: 2)
!56 = distinct !DILexicalBlock(scope: !44, file: !2, line: 20, column: 2)
!57 = !DILocation(line: 20, column: 2, scope: !56)
!58 = !DILocation(line: 21, column: 9, scope: !44)
!59 = !DILocation(line: 21, column: 2, scope: !44)
!60 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 24, type: !61, scopeLine: 25, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !18, retainedNodes: !45)
!61 = !DISubroutineType(types: !62)
!62 = !{!63, !63, !64}
!63 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!64 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !65, size: 64)
!65 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!66 = !DILocalVariable(name: "argc", arg: 1, scope: !60, file: !2, line: 24, type: !63)
!67 = !DILocation(line: 24, column: 14, scope: !60)
!68 = !DILocalVariable(name: "argv", arg: 2, scope: !60, file: !2, line: 24, type: !64)
!69 = !DILocation(line: 24, column: 26, scope: !60)
!70 = !DILocation(line: 26, column: 9, scope: !60)
!71 = !DILocation(line: 26, column: 2, scope: !60)
