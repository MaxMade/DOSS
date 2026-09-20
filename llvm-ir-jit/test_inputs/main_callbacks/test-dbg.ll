; ModuleID = 'main_callbacks/test.c'
source_filename = "main_callbacks/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.ops = type { ptr, ptr, ptr, ptr }

@OPS = dso_local constant %struct.ops { ptr @add, ptr @sub, ptr @mul, ptr @div }, align 8, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @add(i32 noundef %0, i32 noundef %1) #0 !dbg !24 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !26, metadata !DIExpression()), !dbg !27
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !28, metadata !DIExpression()), !dbg !29
  %5 = load i32, ptr %3, align 4, !dbg !30
  %6 = load i32, ptr %4, align 4, !dbg !31
  %7 = add nsw i32 %5, %6, !dbg !32
  ret i32 %7, !dbg !33
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @sub(i32 noundef %0, i32 noundef %1) #0 !dbg !34 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !35, metadata !DIExpression()), !dbg !36
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !37, metadata !DIExpression()), !dbg !38
  %5 = load i32, ptr %3, align 4, !dbg !39
  %6 = load i32, ptr %4, align 4, !dbg !40
  %7 = sub nsw i32 %5, %6, !dbg !41
  ret i32 %7, !dbg !42
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @mul(i32 noundef %0, i32 noundef %1) #0 !dbg !43 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !44, metadata !DIExpression()), !dbg !45
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !46, metadata !DIExpression()), !dbg !47
  %5 = load i32, ptr %3, align 4, !dbg !48
  %6 = load i32, ptr %4, align 4, !dbg !49
  %7 = mul nsw i32 %5, %6, !dbg !50
  ret i32 %7, !dbg !51
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @div(i32 noundef %0, i32 noundef %1) #0 !dbg !52 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !53, metadata !DIExpression()), !dbg !54
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !55, metadata !DIExpression()), !dbg !56
  %5 = load i32, ptr %3, align 4, !dbg !57
  %6 = load i32, ptr %4, align 4, !dbg !58
  %7 = sdiv i32 %5, %6, !dbg !59
  ret i32 %7, !dbg !60
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !61 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !67, metadata !DIExpression()), !dbg !68
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !69, metadata !DIExpression()), !dbg !70
  call void @llvm.dbg.declare(metadata ptr %6, metadata !71, metadata !DIExpression()), !dbg !72
  store i32 0, ptr %6, align 4, !dbg !72
  %7 = load ptr, ptr @OPS, align 8, !dbg !73
  %8 = load i32, ptr %4, align 4, !dbg !74
  %9 = load i32, ptr %4, align 4, !dbg !75
  %10 = call i32 %7(i32 noundef %8, i32 noundef %9), !dbg !76
  %11 = load i32, ptr %6, align 4, !dbg !77
  %12 = add nsw i32 %11, %10, !dbg !77
  store i32 %12, ptr %6, align 4, !dbg !77
  %13 = load ptr, ptr getelementptr inbounds (%struct.ops, ptr @OPS, i32 0, i32 1), align 8, !dbg !78
  %14 = load i32, ptr %4, align 4, !dbg !79
  %15 = load i32, ptr %4, align 4, !dbg !80
  %16 = call i32 %13(i32 noundef %14, i32 noundef %15), !dbg !81
  %17 = load i32, ptr %6, align 4, !dbg !82
  %18 = add nsw i32 %17, %16, !dbg !82
  store i32 %18, ptr %6, align 4, !dbg !82
  %19 = load ptr, ptr getelementptr inbounds (%struct.ops, ptr @OPS, i32 0, i32 2), align 8, !dbg !83
  %20 = load i32, ptr %4, align 4, !dbg !84
  %21 = load i32, ptr %4, align 4, !dbg !85
  %22 = call i32 %19(i32 noundef %20, i32 noundef %21), !dbg !86
  %23 = load i32, ptr %6, align 4, !dbg !87
  %24 = add nsw i32 %23, %22, !dbg !87
  store i32 %24, ptr %6, align 4, !dbg !87
  %25 = load ptr, ptr getelementptr inbounds (%struct.ops, ptr @OPS, i32 0, i32 3), align 8, !dbg !88
  %26 = load i32, ptr %4, align 4, !dbg !89
  %27 = load i32, ptr %4, align 4, !dbg !90
  %28 = call i32 %25(i32 noundef %26, i32 noundef %27), !dbg !91
  %29 = load i32, ptr %6, align 4, !dbg !92
  %30 = add nsw i32 %29, %28, !dbg !92
  store i32 %30, ptr %6, align 4, !dbg !92
  %31 = load i32, ptr %6, align 4, !dbg !93
  ret i32 %31, !dbg !94
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!16, !17, !18, !19, !20, !21, !22}
!llvm.ident = !{!23}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "OPS", scope: !2, file: !3, line: 24, type: !5, isLocal: false, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !4, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "main_callbacks/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "ad9a5a079e123f80e61a91b36af1fad5")
!4 = !{!0}
!5 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !6)
!6 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "ops", file: !3, line: 1, size: 256, elements: !7)
!7 = !{!8, !13, !14, !15}
!8 = !DIDerivedType(tag: DW_TAG_member, name: "add", scope: !6, file: !3, line: 2, baseType: !9, size: 64)
!9 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !10, size: 64)
!10 = !DISubroutineType(types: !11)
!11 = !{!12, !12, !12}
!12 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!13 = !DIDerivedType(tag: DW_TAG_member, name: "sub", scope: !6, file: !3, line: 3, baseType: !9, size: 64, offset: 64)
!14 = !DIDerivedType(tag: DW_TAG_member, name: "mul", scope: !6, file: !3, line: 4, baseType: !9, size: 64, offset: 128)
!15 = !DIDerivedType(tag: DW_TAG_member, name: "div", scope: !6, file: !3, line: 5, baseType: !9, size: 64, offset: 192)
!16 = !{i32 7, !"Dwarf Version", i32 5}
!17 = !{i32 2, !"Debug Info Version", i32 3}
!18 = !{i32 1, !"wchar_size", i32 4}
!19 = !{i32 8, !"PIC Level", i32 2}
!20 = !{i32 7, !"PIE Level", i32 2}
!21 = !{i32 7, !"uwtable", i32 2}
!22 = !{i32 7, !"frame-pointer", i32 2}
!23 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!24 = distinct !DISubprogram(name: "add", scope: !3, file: !3, line: 8, type: !10, scopeLine: 8, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !25)
!25 = !{}
!26 = !DILocalVariable(name: "x", arg: 1, scope: !24, file: !3, line: 8, type: !12)
!27 = !DILocation(line: 8, column: 20, scope: !24)
!28 = !DILocalVariable(name: "y", arg: 2, scope: !24, file: !3, line: 8, type: !12)
!29 = !DILocation(line: 8, column: 27, scope: !24)
!30 = !DILocation(line: 9, column: 9, scope: !24)
!31 = !DILocation(line: 9, column: 13, scope: !24)
!32 = !DILocation(line: 9, column: 11, scope: !24)
!33 = !DILocation(line: 9, column: 2, scope: !24)
!34 = distinct !DISubprogram(name: "sub", scope: !3, file: !3, line: 12, type: !10, scopeLine: 12, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !25)
!35 = !DILocalVariable(name: "x", arg: 1, scope: !34, file: !3, line: 12, type: !12)
!36 = !DILocation(line: 12, column: 20, scope: !34)
!37 = !DILocalVariable(name: "y", arg: 2, scope: !34, file: !3, line: 12, type: !12)
!38 = !DILocation(line: 12, column: 27, scope: !34)
!39 = !DILocation(line: 13, column: 9, scope: !34)
!40 = !DILocation(line: 13, column: 13, scope: !34)
!41 = !DILocation(line: 13, column: 11, scope: !34)
!42 = !DILocation(line: 13, column: 2, scope: !34)
!43 = distinct !DISubprogram(name: "mul", scope: !3, file: !3, line: 16, type: !10, scopeLine: 16, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !25)
!44 = !DILocalVariable(name: "x", arg: 1, scope: !43, file: !3, line: 16, type: !12)
!45 = !DILocation(line: 16, column: 20, scope: !43)
!46 = !DILocalVariable(name: "y", arg: 2, scope: !43, file: !3, line: 16, type: !12)
!47 = !DILocation(line: 16, column: 27, scope: !43)
!48 = !DILocation(line: 17, column: 9, scope: !43)
!49 = !DILocation(line: 17, column: 13, scope: !43)
!50 = !DILocation(line: 17, column: 11, scope: !43)
!51 = !DILocation(line: 17, column: 2, scope: !43)
!52 = distinct !DISubprogram(name: "div", scope: !3, file: !3, line: 20, type: !10, scopeLine: 20, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !25)
!53 = !DILocalVariable(name: "x", arg: 1, scope: !52, file: !3, line: 20, type: !12)
!54 = !DILocation(line: 20, column: 20, scope: !52)
!55 = !DILocalVariable(name: "y", arg: 2, scope: !52, file: !3, line: 20, type: !12)
!56 = !DILocation(line: 20, column: 27, scope: !52)
!57 = !DILocation(line: 21, column: 9, scope: !52)
!58 = !DILocation(line: 21, column: 13, scope: !52)
!59 = !DILocation(line: 21, column: 11, scope: !52)
!60 = !DILocation(line: 21, column: 2, scope: !52)
!61 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 31, type: !62, scopeLine: 32, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !25)
!62 = !DISubroutineType(types: !63)
!63 = !{!12, !12, !64}
!64 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !65, size: 64)
!65 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !66, size: 64)
!66 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!67 = !DILocalVariable(name: "argc", arg: 1, scope: !61, file: !3, line: 31, type: !12)
!68 = !DILocation(line: 31, column: 15, scope: !61)
!69 = !DILocalVariable(name: "argv", arg: 2, scope: !61, file: !3, line: 31, type: !64)
!70 = !DILocation(line: 31, column: 27, scope: !61)
!71 = !DILocalVariable(name: "ret", scope: !61, file: !3, line: 33, type: !12)
!72 = !DILocation(line: 33, column: 6, scope: !61)
!73 = !DILocation(line: 34, column: 13, scope: !61)
!74 = !DILocation(line: 34, column: 17, scope: !61)
!75 = !DILocation(line: 34, column: 23, scope: !61)
!76 = !DILocation(line: 34, column: 9, scope: !61)
!77 = !DILocation(line: 34, column: 6, scope: !61)
!78 = !DILocation(line: 35, column: 13, scope: !61)
!79 = !DILocation(line: 35, column: 17, scope: !61)
!80 = !DILocation(line: 35, column: 23, scope: !61)
!81 = !DILocation(line: 35, column: 9, scope: !61)
!82 = !DILocation(line: 35, column: 6, scope: !61)
!83 = !DILocation(line: 36, column: 13, scope: !61)
!84 = !DILocation(line: 36, column: 17, scope: !61)
!85 = !DILocation(line: 36, column: 23, scope: !61)
!86 = !DILocation(line: 36, column: 9, scope: !61)
!87 = !DILocation(line: 36, column: 6, scope: !61)
!88 = !DILocation(line: 37, column: 13, scope: !61)
!89 = !DILocation(line: 37, column: 17, scope: !61)
!90 = !DILocation(line: 37, column: 23, scope: !61)
!91 = !DILocation(line: 37, column: 9, scope: !61)
!92 = !DILocation(line: 37, column: 6, scope: !61)
!93 = !DILocation(line: 38, column: 9, scope: !61)
!94 = !DILocation(line: 38, column: 2, scope: !61)
