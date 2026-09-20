; ModuleID = 'main_assert/test.c'
source_filename = "main_assert/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@stderr = external global ptr, align 8
@.str = private unnamed_addr constant [33 x i8] c"%s:%d: %s: Assertion %s failed.\0A\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [2 x i8] c"0\00", align 1, !dbg !7
@.str.2 = private unnamed_addr constant [19 x i8] c"main_assert/test.c\00", align 1, !dbg !12
@__func__.main = private unnamed_addr constant [5 x i8] c"main\00", align 1, !dbg !17

; Function Attrs: noinline noreturn nounwind optnone uwtable
define dso_local void @assert_failed(ptr noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 !dbg !33 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !39, metadata !DIExpression()), !dbg !40
  store ptr %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !41, metadata !DIExpression()), !dbg !42
  store i32 %2, ptr %7, align 4
  call void @llvm.dbg.declare(metadata ptr %7, metadata !43, metadata !DIExpression()), !dbg !44
  store ptr %3, ptr %8, align 8
  call void @llvm.dbg.declare(metadata ptr %8, metadata !45, metadata !DIExpression()), !dbg !46
  %9 = load ptr, ptr @stderr, align 8, !dbg !47
  %10 = load ptr, ptr %6, align 8, !dbg !48
  %11 = load i32, ptr %7, align 4, !dbg !49
  %12 = load ptr, ptr %8, align 8, !dbg !50
  %13 = load ptr, ptr %5, align 8, !dbg !51
  %14 = call i32 (ptr, ptr, ...) @fprintf(ptr noundef %9, ptr noundef @.str, ptr noundef %10, i32 noundef %11, ptr noundef %12, ptr noundef %13), !dbg !52
  br label %15, !dbg !53

15:                                               ; preds = %4, %15
  br label %15, !dbg !53, !llvm.loop !54
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

declare i32 @fprintf(ptr noundef, ptr noundef, ...) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #3 !dbg !56 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !61, metadata !DIExpression()), !dbg !62
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !63, metadata !DIExpression()), !dbg !64
  %6 = load i32, ptr %4, align 4, !dbg !65
  switch i32 %6, label %12 [
    i32 2, label %7
  ], !dbg !66

7:                                                ; preds = %2
  %8 = load ptr, ptr %5, align 8, !dbg !67
  %9 = getelementptr inbounds ptr, ptr %8, i64 1, !dbg !67
  %10 = load ptr, ptr %9, align 8, !dbg !67
  %11 = call i32 @atoi(ptr noundef %10) #5, !dbg !69
  store i32 %11, ptr %3, align 4, !dbg !70
  br label %16, !dbg !70

12:                                               ; preds = %2
  br label %13, !dbg !71

13:                                               ; preds = %12
  call void @assert_failed(ptr noundef @.str.1, ptr noundef @.str.2, i32 noundef 22, ptr noundef @__func__.main) #6, !dbg !72
  unreachable, !dbg !72

14:                                               ; No predecessors!
  br label %15, !dbg !76

15:                                               ; preds = %14
  store i32 0, ptr %3, align 4, !dbg !77
  br label %16, !dbg !77

16:                                               ; preds = %15, %7
  %17 = load i32, ptr %3, align 4, !dbg !78
  ret i32 %17, !dbg !78
}

; Function Attrs: nounwind willreturn memory(read)
declare i32 @atoi(ptr noundef) #4

attributes #0 = { noinline noreturn nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nounwind willreturn memory(read) "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { nounwind willreturn memory(read) }
attributes #6 = { noreturn }

!llvm.dbg.cu = !{!23}
!llvm.module.flags = !{!25, !26, !27, !28, !29, !30, !31}
!llvm.ident = !{!32}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 12, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "main_assert/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "d027ad3ebd25211f21af092141d51804")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 264, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 33)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 22, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 16, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 2)
!12 = !DIGlobalVariableExpression(var: !13, expr: !DIExpression())
!13 = distinct !DIGlobalVariable(scope: null, file: !2, line: 22, type: !14, isLocal: true, isDefinition: true)
!14 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 152, elements: !15)
!15 = !{!16}
!16 = !DISubrange(count: 19)
!17 = !DIGlobalVariableExpression(var: !18, expr: !DIExpression())
!18 = distinct !DIGlobalVariable(scope: null, file: !2, line: 22, type: !19, isLocal: true, isDefinition: true)
!19 = !DICompositeType(tag: DW_TAG_array_type, baseType: !20, size: 40, elements: !21)
!20 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!21 = !{!22}
!22 = !DISubrange(count: 5)
!23 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !24, splitDebugInlining: false, nameTableKind: None)
!24 = !{!0, !7, !12, !17}
!25 = !{i32 7, !"Dwarf Version", i32 5}
!26 = !{i32 2, !"Debug Info Version", i32 3}
!27 = !{i32 1, !"wchar_size", i32 4}
!28 = !{i32 8, !"PIC Level", i32 2}
!29 = !{i32 7, !"PIE Level", i32 2}
!30 = !{i32 7, !"uwtable", i32 2}
!31 = !{i32 7, !"frame-pointer", i32 2}
!32 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!33 = distinct !DISubprogram(name: "assert_failed", scope: !2, file: !2, line: 11, type: !34, scopeLine: 11, flags: DIFlagPrototyped | DIFlagNoReturn, spFlags: DISPFlagDefinition, unit: !23, retainedNodes: !38)
!34 = !DISubroutineType(types: !35)
!35 = !{null, !36, !36, !37, !36}
!36 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !20, size: 64)
!37 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!38 = !{}
!39 = !DILocalVariable(name: "ass", arg: 1, scope: !33, file: !2, line: 11, type: !36)
!40 = !DILocation(line: 11, column: 62, scope: !33)
!41 = !DILocalVariable(name: "file", arg: 2, scope: !33, file: !2, line: 11, type: !36)
!42 = !DILocation(line: 11, column: 79, scope: !33)
!43 = !DILocalVariable(name: "line", arg: 3, scope: !33, file: !2, line: 11, type: !37)
!44 = !DILocation(line: 11, column: 89, scope: !33)
!45 = !DILocalVariable(name: "func", arg: 4, scope: !33, file: !2, line: 11, type: !36)
!46 = !DILocation(line: 11, column: 107, scope: !33)
!47 = !DILocation(line: 12, column: 10, scope: !33)
!48 = !DILocation(line: 12, column: 55, scope: !33)
!49 = !DILocation(line: 12, column: 61, scope: !33)
!50 = !DILocation(line: 12, column: 67, scope: !33)
!51 = !DILocation(line: 12, column: 73, scope: !33)
!52 = !DILocation(line: 12, column: 2, scope: !33)
!53 = !DILocation(line: 13, column: 2, scope: !33)
!54 = distinct !{!54, !53, !55}
!55 = !DILocation(line: 13, column: 11, scope: !33)
!56 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 16, type: !57, scopeLine: 17, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !23, retainedNodes: !38)
!57 = !DISubroutineType(types: !58)
!58 = !{!37, !37, !59}
!59 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !60, size: 64)
!60 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!61 = !DILocalVariable(name: "argc", arg: 1, scope: !56, file: !2, line: 16, type: !37)
!62 = !DILocation(line: 16, column: 15, scope: !56)
!63 = !DILocalVariable(name: "argv", arg: 2, scope: !56, file: !2, line: 16, type: !59)
!64 = !DILocation(line: 16, column: 27, scope: !56)
!65 = !DILocation(line: 18, column: 10, scope: !56)
!66 = !DILocation(line: 18, column: 2, scope: !56)
!67 = !DILocation(line: 20, column: 15, scope: !68)
!68 = distinct !DILexicalBlock(scope: !56, file: !2, line: 18, column: 16)
!69 = !DILocation(line: 20, column: 10, scope: !68)
!70 = !DILocation(line: 20, column: 3, scope: !68)
!71 = !DILocation(line: 22, column: 3, scope: !68)
!72 = !DILocation(line: 22, column: 3, scope: !73)
!73 = distinct !DILexicalBlock(scope: !74, file: !2, line: 22, column: 3)
!74 = distinct !DILexicalBlock(scope: !75, file: !2, line: 22, column: 3)
!75 = distinct !DILexicalBlock(scope: !68, file: !2, line: 22, column: 3)
!76 = !DILocation(line: 23, column: 2, scope: !68)
!77 = !DILocation(line: 24, column: 2, scope: !56)
!78 = !DILocation(line: 25, column: 1, scope: !56)
