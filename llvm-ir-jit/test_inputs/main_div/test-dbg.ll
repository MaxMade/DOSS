; ModuleID = 'main_div/test.c'
source_filename = "main_div/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @signed_div(i32 noundef %0, i32 noundef %1) #0 !dbg !12 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !17, metadata !DIExpression()), !dbg !18
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !19, metadata !DIExpression()), !dbg !20
  %5 = load i32, ptr %3, align 4, !dbg !21
  %6 = load i32, ptr %4, align 4, !dbg !22
  %7 = sdiv i32 %5, %6, !dbg !23
  ret i32 %7, !dbg !24
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @signed_rem(i32 noundef %0, i32 noundef %1) #0 !dbg !25 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !26, metadata !DIExpression()), !dbg !27
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !28, metadata !DIExpression()), !dbg !29
  %5 = load i32, ptr %3, align 4, !dbg !30
  %6 = load i32, ptr %4, align 4, !dbg !31
  %7 = srem i32 %5, %6, !dbg !32
  ret i32 %7, !dbg !33
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @unsigned_div(i32 noundef %0, i32 noundef %1) #0 !dbg !34 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !37, metadata !DIExpression()), !dbg !38
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !39, metadata !DIExpression()), !dbg !40
  %5 = load i32, ptr %3, align 4, !dbg !41
  %6 = load i32, ptr %4, align 4, !dbg !42
  %7 = udiv i32 %5, %6, !dbg !43
  ret i32 %7, !dbg !44
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @unsigned_rem(i32 noundef %0, i32 noundef %1) #0 !dbg !45 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !46, metadata !DIExpression()), !dbg !47
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !48, metadata !DIExpression()), !dbg !49
  %5 = load i32, ptr %3, align 4, !dbg !50
  %6 = load i32, ptr %4, align 4, !dbg !51
  %7 = urem i32 %5, %6, !dbg !52
  ret i32 %7, !dbg !53
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !54 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !60, metadata !DIExpression()), !dbg !61
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !62, metadata !DIExpression()), !dbg !63
  call void @llvm.dbg.declare(metadata ptr %6, metadata !64, metadata !DIExpression()), !dbg !65
  store i32 3, ptr %6, align 4, !dbg !65
  call void @llvm.dbg.declare(metadata ptr %7, metadata !66, metadata !DIExpression()), !dbg !67
  %11 = load i32, ptr %4, align 4, !dbg !68
  %12 = load i32, ptr %6, align 4, !dbg !69
  %13 = call i32 @unsigned_div(i32 noundef %11, i32 noundef %12), !dbg !70
  store i32 %13, ptr %7, align 4, !dbg !67
  call void @llvm.dbg.declare(metadata ptr %8, metadata !71, metadata !DIExpression()), !dbg !72
  %14 = load i32, ptr %4, align 4, !dbg !73
  %15 = load i32, ptr %6, align 4, !dbg !74
  %16 = call i32 @unsigned_rem(i32 noundef %14, i32 noundef %15), !dbg !75
  store i32 %16, ptr %8, align 4, !dbg !72
  call void @llvm.dbg.declare(metadata ptr %9, metadata !76, metadata !DIExpression()), !dbg !77
  %17 = load i32, ptr %4, align 4, !dbg !78
  %18 = load i32, ptr %6, align 4, !dbg !79
  %19 = call i32 @signed_div(i32 noundef %17, i32 noundef %18), !dbg !80
  store i32 %19, ptr %9, align 4, !dbg !77
  call void @llvm.dbg.declare(metadata ptr %10, metadata !81, metadata !DIExpression()), !dbg !82
  %20 = load i32, ptr %4, align 4, !dbg !83
  %21 = load i32, ptr %6, align 4, !dbg !84
  %22 = call i32 @signed_div(i32 noundef %20, i32 noundef %21), !dbg !85
  store i32 %22, ptr %10, align 4, !dbg !82
  %23 = load i32, ptr %7, align 4, !dbg !86
  %24 = load i32, ptr %6, align 4, !dbg !87
  %25 = mul i32 %23, %24, !dbg !88
  %26 = load i32, ptr %8, align 4, !dbg !89
  %27 = add i32 %25, %26, !dbg !90
  %28 = load i32, ptr %9, align 4, !dbg !91
  %29 = load i32, ptr %6, align 4, !dbg !92
  %30 = mul nsw i32 %28, %29, !dbg !93
  %31 = load i32, ptr %10, align 4, !dbg !94
  %32 = add nsw i32 %30, %31, !dbg !95
  %33 = add i32 %27, %32, !dbg !96
  ret i32 %33, !dbg !97
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!4, !5, !6, !7, !8, !9, !10}
!llvm.ident = !{!11}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !2, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_div/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "ef4b1660f97050885d161d226a061637")
!2 = !{!3}
!3 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!4 = !{i32 7, !"Dwarf Version", i32 5}
!5 = !{i32 2, !"Debug Info Version", i32 3}
!6 = !{i32 1, !"wchar_size", i32 4}
!7 = !{i32 8, !"PIC Level", i32 2}
!8 = !{i32 7, !"PIE Level", i32 2}
!9 = !{i32 7, !"uwtable", i32 2}
!10 = !{i32 7, !"frame-pointer", i32 2}
!11 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!12 = distinct !DISubprogram(name: "signed_div", scope: !1, file: !1, line: 1, type: !13, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !16)
!13 = !DISubroutineType(types: !14)
!14 = !{!15, !15, !15}
!15 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!16 = !{}
!17 = !DILocalVariable(name: "divisor", arg: 1, scope: !12, file: !1, line: 1, type: !15)
!18 = !DILocation(line: 1, column: 20, scope: !12)
!19 = !DILocalVariable(name: "dividend", arg: 2, scope: !12, file: !1, line: 1, type: !15)
!20 = !DILocation(line: 1, column: 33, scope: !12)
!21 = !DILocation(line: 2, column: 9, scope: !12)
!22 = !DILocation(line: 2, column: 19, scope: !12)
!23 = !DILocation(line: 2, column: 17, scope: !12)
!24 = !DILocation(line: 2, column: 2, scope: !12)
!25 = distinct !DISubprogram(name: "signed_rem", scope: !1, file: !1, line: 5, type: !13, scopeLine: 5, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !16)
!26 = !DILocalVariable(name: "divisor", arg: 1, scope: !25, file: !1, line: 5, type: !15)
!27 = !DILocation(line: 5, column: 20, scope: !25)
!28 = !DILocalVariable(name: "dividend", arg: 2, scope: !25, file: !1, line: 5, type: !15)
!29 = !DILocation(line: 5, column: 33, scope: !25)
!30 = !DILocation(line: 6, column: 9, scope: !25)
!31 = !DILocation(line: 6, column: 19, scope: !25)
!32 = !DILocation(line: 6, column: 17, scope: !25)
!33 = !DILocation(line: 6, column: 2, scope: !25)
!34 = distinct !DISubprogram(name: "unsigned_div", scope: !1, file: !1, line: 9, type: !35, scopeLine: 9, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !16)
!35 = !DISubroutineType(types: !36)
!36 = !{!3, !3, !3}
!37 = !DILocalVariable(name: "divisor", arg: 1, scope: !34, file: !1, line: 9, type: !3)
!38 = !DILocation(line: 9, column: 32, scope: !34)
!39 = !DILocalVariable(name: "dividend", arg: 2, scope: !34, file: !1, line: 9, type: !3)
!40 = !DILocation(line: 9, column: 50, scope: !34)
!41 = !DILocation(line: 10, column: 9, scope: !34)
!42 = !DILocation(line: 10, column: 19, scope: !34)
!43 = !DILocation(line: 10, column: 17, scope: !34)
!44 = !DILocation(line: 10, column: 2, scope: !34)
!45 = distinct !DISubprogram(name: "unsigned_rem", scope: !1, file: !1, line: 13, type: !35, scopeLine: 13, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !16)
!46 = !DILocalVariable(name: "divisor", arg: 1, scope: !45, file: !1, line: 13, type: !3)
!47 = !DILocation(line: 13, column: 32, scope: !45)
!48 = !DILocalVariable(name: "dividend", arg: 2, scope: !45, file: !1, line: 13, type: !3)
!49 = !DILocation(line: 13, column: 50, scope: !45)
!50 = !DILocation(line: 14, column: 9, scope: !45)
!51 = !DILocation(line: 14, column: 19, scope: !45)
!52 = !DILocation(line: 14, column: 17, scope: !45)
!53 = !DILocation(line: 14, column: 2, scope: !45)
!54 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 17, type: !55, scopeLine: 18, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !16)
!55 = !DISubroutineType(types: !56)
!56 = !{!15, !15, !57}
!57 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !58, size: 64)
!58 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !59, size: 64)
!59 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!60 = !DILocalVariable(name: "argc", arg: 1, scope: !54, file: !1, line: 17, type: !15)
!61 = !DILocation(line: 17, column: 15, scope: !54)
!62 = !DILocalVariable(name: "argv", arg: 2, scope: !54, file: !1, line: 17, type: !57)
!63 = !DILocation(line: 17, column: 27, scope: !54)
!64 = !DILocalVariable(name: "dividend", scope: !54, file: !1, line: 19, type: !15)
!65 = !DILocation(line: 19, column: 6, scope: !54)
!66 = !DILocalVariable(name: "unsigned_div_result", scope: !54, file: !1, line: 21, type: !3)
!67 = !DILocation(line: 21, column: 11, scope: !54)
!68 = !DILocation(line: 21, column: 57, scope: !54)
!69 = !DILocation(line: 21, column: 63, scope: !54)
!70 = !DILocation(line: 21, column: 33, scope: !54)
!71 = !DILocalVariable(name: "unsigned_rem_result", scope: !54, file: !1, line: 22, type: !3)
!72 = !DILocation(line: 22, column: 11, scope: !54)
!73 = !DILocation(line: 22, column: 57, scope: !54)
!74 = !DILocation(line: 22, column: 63, scope: !54)
!75 = !DILocation(line: 22, column: 33, scope: !54)
!76 = !DILocalVariable(name: "signed_div_result", scope: !54, file: !1, line: 23, type: !15)
!77 = !DILocation(line: 23, column: 6, scope: !54)
!78 = !DILocation(line: 23, column: 37, scope: !54)
!79 = !DILocation(line: 23, column: 43, scope: !54)
!80 = !DILocation(line: 23, column: 26, scope: !54)
!81 = !DILocalVariable(name: "signed_rem_result", scope: !54, file: !1, line: 24, type: !15)
!82 = !DILocation(line: 24, column: 6, scope: !54)
!83 = !DILocation(line: 24, column: 37, scope: !54)
!84 = !DILocation(line: 24, column: 43, scope: !54)
!85 = !DILocation(line: 24, column: 26, scope: !54)
!86 = !DILocation(line: 26, column: 10, scope: !54)
!87 = !DILocation(line: 26, column: 32, scope: !54)
!88 = !DILocation(line: 26, column: 30, scope: !54)
!89 = !DILocation(line: 26, column: 43, scope: !54)
!90 = !DILocation(line: 26, column: 41, scope: !54)
!91 = !DILocation(line: 26, column: 67, scope: !54)
!92 = !DILocation(line: 26, column: 87, scope: !54)
!93 = !DILocation(line: 26, column: 85, scope: !54)
!94 = !DILocation(line: 26, column: 98, scope: !54)
!95 = !DILocation(line: 26, column: 96, scope: !54)
!96 = !DILocation(line: 26, column: 64, scope: !54)
!97 = !DILocation(line: 26, column: 2, scope: !54)
